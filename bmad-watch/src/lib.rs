//! bmad-watch — watcher filesystem (notify + debounce) du cockpit BMAStudio.
//!
//! Backend retenu : [`PollWatcher`] de la crate `notify` (intervalle [`POLL_INTERVAL`]), pas
//! le backend inotify en mode récursif — vérifié au strace sur build réel (slice E03-REQ-01)
//! que l'inotify récursif de notify 9 ne pose des watches QUE sur les répertoires : une édition
//! du CONTENU d'un fichier existant ne produit aucun event, silencieusement. Le polling compare
//! l'arbre à chaque intervalle et émet Create/Modify/Remove réels ; à l'échelle d'une arborescence
//! de skills c'est négligeable, et le contrat « notify + debounce 300 ms » est respecté au crate près.
//!
//! Émet des snapshots complets versionnés (vN), jamais des diffs incrémentaux ;
//! l'état affiché ne peut donc pas diverger du disque (INV-3 : le recompute repart
//! TOUJOURS du filesystem, jamais d'un état antérieur). Livraison E03-REQ-01 :
//! `spawn` met en place notify sur un répertoire surveillé avec consolidation par
//! fenêtre de quiétude ([`DEBOUNCE`]) — une rafale d'events ne déclenche qu'UN seul
//! recompute, émis en [`Snapshot`] `{version, état complet, horodatage}` sur le
//! channel mpsc interne retourné (contrat solution design « flux lecture live »).
//!
//! Idempotence structurelle : la seule politique est le remplacement intégral par vN
//! plus récent côté consommateur — pas de file à rejouer, pas d'ordre critique. Un
//! event perdu se répare au prochain recompute complet (ou à celui du spawn, BOOTSTRAP).

use notify::Watcher as _;
use std::path::{Path, PathBuf};
use std::sync::mpsc::{self, Receiver};
use std::time::{Duration, SystemTime};

/// Contrat de fraîcheur : fenêtre de quiétude entre le dernier event d'une rafale et
/// son recompute (solution design « write atomique, debounce 300 ms » — EARS E03-REQ-01).
pub const DEBOUNCE: Duration = Duration::from_millis(300);

/// Intervalle de sondage du PollWatcher : détection d'un event dans ~250 ms + quiétude 300 ms
/// ⇒ réponse écran bien sous la seconde exigée par l'AC E03-REQ-01.
const POLL_INTERVAL: Duration = Duration::from_millis(250);

/// Instantané complet du modèle d'app : version strictement croissante depuis le spawn,
/// horodatage de prise (la fraîcheur horodatée fait foi — INV-2), état RECOMPUTÉ ENTIER
/// depuis le disque à cet instant. Jamais un delta.
pub struct Snapshot<T> {
    pub version: u64,
    pub taken_at: SystemTime,
    pub state: T,
}

/// Met en place le watcher sur `watch_dir` (récursif) avec la closure de recompute
/// fournie. Émet immédiatement un snapshot v1 (recompute initial au démarrage — répare
/// tout état périmé sans file), puis un [`Snapshot`] par rafale consolidée : chaque
/// event notify réarme le chronomètre, et seule l'expiration de `debounce` de quiétude
/// clôt une rafale pour un recompute complet. Versions strictement croissantes.
///
/// Retourne `None` si la surveillance n'a pas pu être armée (répertoire absent ou
/// illisible) — jamais panique : l'app continue avec son état courant, et la cause est
/// loggée sur stderr explicitement (la dégradation VISIBLE à l'écran est E03-REQ-03).
/// Le thread détaché s'arrête quand le `Receiver` retourné est dropé — constaté au
/// prochain snapshot à livrer ; en veille sans event il ne coûte rien.
pub fn spawn<F, T>(watch_dir: impl Into<PathBuf>, debounce: Duration, mut recompute: F) -> Option<Receiver<Snapshot<T>>>
where
    T: Send + 'static,
    F: FnMut() -> T + Send + 'static,
{
    let watch_dir = watch_dir.into();

    // Channel interne d'events notify (process local — pas de sérialisation IPC).
    let (event_tx, event_rx) = mpsc::channel::<notify::Result<notify::Event>>();
    let mut watcher = match notify::PollWatcher::new(
        move |res: notify::Result<notify::Event>| {
            // Échec d'envoi : le thread watcher est parti — l'event se perd sans bruit,
            // c'est la politique « pas de file à rejouer » (réparation au prochain recompute).
            let _ = event_tx.send(res);
        },
        notify::Config::default().with_poll_interval(POLL_INTERVAL),
    ) {
        Ok(w) => w,
        Err(err) => return report_unwatchable(&watch_dir, &format!("watcher poll indisponible : {err}")),
    };

    // Armement de la surveillance ; l'échec (racine absente/illisible) suit ERREUR_RACINE.
    if let Err(err) = watcher.watch(&watch_dir, notify::RecursiveMode::Recursive) {
        return report_unwatchable(&watch_dir, &err.to_string());
    }

    // Channel interne livré au consommateur (état app) : snapshots vN complets.
    let (snapshot_tx, snapshot_rx) = mpsc::channel::<Snapshot<T>>();

    std::thread::spawn(move || {
        // `watcher` tenu vivant par ce thread ; notify pousse ses events dans event_tx
        // tant qu'il vit (fin du process ou drop du Receiver côté consommateur).
        let _keep_watcher_alive = watcher;
        let mut version: u64 = 0;

        // BOOTSTRAP : recompute complet initial, émis avant tout event — répare un éventuel
        // état périmé sans file à rejouer (matrice EARS E03-REQ-01).
        version += 1;
        let state = recompute();
        eprintln!("[bmad-watch] v{version} — snapshot initial au démarrage ({})", watch_dir.display());
        if snapshot_tx.send(Snapshot { version, taken_at: SystemTime::now(), state }).is_err() {
            return; // consommateur déjà parti.
        }

        'rafales: loop {
            // Attente du PREMIER event significatif d'une rafale ; en veille on reste armé.
            let mut count = 0usize;
            match event_rx.recv_timeout(debounce) {
                Ok(Ok(ev)) if is_signal(&ev.kind) => count += 1,
                // Les events d'ACCÈS (ouverts/fermés de handles, non mutants) ne comptent jamais
                // comme signal : notre propre recompute en produit et les compter auto-exciterait
                // la boucle en continu (constaté sur build réel avec le backend inotify, slice
                // E03-REQ-01). Garde-fou conservé quel que soit le backend.
                Ok(Ok(_)) => {}
                Ok(Err(err)) => eprintln!("[bmad-watch] erreur notify ignorée ({err}) — réparation au prochain recompute complet"),
                // La VEILLE est l'état normal : un timeout de quiétude sans event ne tue rien,
                // on reste armé. Seul le channel interne mort clôt la boucle.
                Err(mpsc::RecvTimeoutError::Timeout) => continue 'rafales,
                Err(mpsc::RecvTimeoutError::Disconnected) => break 'rafales,
            }
            // Consolidation : chaque event significatif suivant réarme le chronomètre ; seule
            // l'expiration de `debounce` de quiétude clôt la rafale (un recompute par rafale).
            while let Ok(res) = event_rx.recv_timeout(debounce) {
                match res {
                    Ok(ev) if is_signal(&ev.kind) => count += 1,
                    Ok(_) => {}
                    Err(err) => eprintln!("[bmad-watch] erreur notify ignorée ({err}) — réparation au prochain recompute complet"),
                }
            }

            // Rafale SANS event significatif (pur bruit d'accès, ou premier match non-signal)
            // : aucun recompute, aucune livraison — on reste armé. C'est ce garde-fou qui
            // coupe la boucle d'auto-excitation (recompute → accès → rafale vide → …).
            if count == 0 {
                continue 'rafales;
            }

            version += 1;
            let state = recompute(); // Recompute COMPLET depuis le disque à cet instant — INV-3.
            eprintln!("[bmad-watch] v{version} — {count} event(s) consolidé(s), recompute complet livré");

            // Erreur d'envoi : le consommateur a dropé le Receiver — on s'arrête proprement.
            if snapshot_tx.send(Snapshot { version, taken_at: SystemTime::now(), state }).is_err() {
                break 'rafales;
            }
        }
    });

    Some(snapshot_rx)
}

/// Un event compte comme signal de changement uniquement s'il décrit une création,
/// modification ou suppression — jamais un simple accès (cf. commentaire de boucle).
fn is_signal(kind: &notify::EventKind) -> bool {
    !kind.is_access()
}

/// Cause d'un armement impossible, loggée explicitement sur stderr (jamais silencieuse),
/// puis signalée par `None` au consommateur qui conserve son état courant.
fn report_unwatchable<T>(watch_dir: &Path, cause: &str) -> Option<Receiver<Snapshot<T>>> {
    eprintln!(
        "[bmad-watch] surveillance impossible sur {} ({cause}) — le catalogue reste figé sur son état de démarrage",
        watch_dir.display()
    );
    None
}

#[cfg(test)]
mod tests {
    use super::*;
    use std::sync::{Arc, Mutex};

    /// Recompute de test : liste TRIÉE des noms d'entrée du répertoire (état complet
    /// relu du disque à chaque appel — pas de cache), avec compteur d'appels partagé.
    fn listing_recompute(dir: PathBuf, calls: Arc<Mutex<u32>>) -> impl FnMut() -> Vec<String> + Send {
        move || {
            *calls.lock().unwrap() += 1;
            let mut names = std::fs::read_dir(&dir)
                .map(|rd| {
                    rd.filter_map(|e| e.ok())
                        .filter_map(|e| e.file_name().into_string().ok())
                        .collect::<Vec<String>>()
                })
                .unwrap_or_default();
            names.sort();
            names
        }
    }

    /// Attend un snapshot de version ≥ `v` (deadline bornée — jamais de blocage infini).
    fn recv_at_least(rx: &Receiver<Snapshot<Vec<String>>>, v: u64) -> Snapshot<Vec<String>> {
        let deadline = std::time::Instant::now() + Duration::from_secs(5);
        loop {
            match rx.recv_timeout(Duration::from_millis(100)) {
                Ok(s) if s.version >= v => return s,
                Ok(_) => continue, // snapshot intermédiaire plus ancien — ignoré.
                Err(mpsc::RecvTimeoutError::Timeout) => {
                    assert!(
                        std::time::Instant::now() < deadline,
                        "aucun snapshot v{v} dans les 5 s"
                    );
                }
                Err(e) => panic!("channel interrompu : {e}"),
            }
        }
    }

    /// BOOTSTRAP (matrice E03-REQ-01) : un snapshot est émis au spawn, avant tout event.
    #[test]
    fn bootstrap_snapshot_emis_au_spawn() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("skill-a")).unwrap();

        let calls = Arc::new(Mutex::new(0));
        let rx = spawn(
            dir.path().to_path_buf(),
            DEBOUNCE,
            listing_recompute(dir.path().to_path_buf(), Arc::clone(&calls)),
        )
        .unwrap();

        let snap = recv_at_least(&rx, 1);
        assert_eq!(snap.version, 1);
        assert_eq!(snap.state, vec!["skill-a".to_owned()]);
    }

    /// HAPPY_PATH + RAFALE_MULTI_EVENTS (matrice) : une rafale d'écritures rapprochées ne
    /// déclenche qu'UN recompute ; versions strictement croissantes et état toujours relu
    /// du disque au moment de la prise (INV-3).
    #[test]
    fn rafale_un_seul_recompute_versions_croissantes_depuis_disque() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("skill-a")).unwrap();

        let calls = Arc::new(Mutex::new(0));
        let rx = spawn(
            dir.path().to_path_buf(),
            DEBOUNCE,
            listing_recompute(dir.path().to_path_buf(), Arc::clone(&calls)),
        )
        .unwrap();

        let v1 = recv_at_least(&rx, 1); // BOOTSTRAP : recompute initial.
        assert_eq!(v1.state.len(), 1);

        // VEILLE prolongée sans aucun event (≥ deux fenêtres de quiétude) : le watcher doit
        // rester armé — une édition post-veille déclenche toujours la rafale. Régression du
        // suicide au premier timeout (slice E03-REQ-01, constaté sur build réel).
        std::thread::sleep(DEBOUNCE * 2);

        // Rafale : trois écritures rapprochées (< debounce entre elles) — création, contenu,
        // puis suppression d'un temporaire VRAIMENT créé (event sans effet sur l'état final).
        std::fs::create_dir(dir.path().join("skill-b")).unwrap();
        std::fs::write(dir.path().join("skill-b").join("SKILL.md"), "# b").unwrap();
        let tmp = dir.path().join("skill-a").join("vide.tmp");
        std::fs::write(&tmp, b"").unwrap();
        std::fs::remove_file(&tmp).unwrap();

        let v2 = recv_at_least(&rx, 2);
        assert_eq!(v2.version, 2, "une rafale = un seul snapshot — pas un par event");
        assert!(v2.taken_at >= v1.taken_at);
        // État COMPLET relu du disque à la prise (INV-3).
        assert_eq!(v2.state, vec!["skill-a".to_owned(), "skill-b".to_owned()]);

        // La rafale n'a produit QUE le recompute de v2 au-delà du bootstrap.
        let total = *calls.lock().unwrap();
        assert_eq!(total, 2, "recompute attendu : bootstrap + une seule rafale");
    }

    /// E03-REQ-02 / INTERRUPTION (« event perdu ou surveillance interrompue → réparation ») :
    /// cycle complet arrêt → éditions pendant l'arrêt → relance. La série 1 est interrompue
    /// (Receiver dropé), le disque bouge dans l'intervalle, puis re-spawn : le BOOTSTRAP du
    /// nouveau watcher délivre l'état COMPLET relu de la vérité disque courante — rien de la
    /// période d'arrêt ne persiste, et aucune file à rejouer n'existe (il n'y a jamais eu de
    /// diffs : chaque snapshot est un recompute intégral INV-3).
    #[test]
    fn reparation_complete_apres_interruption_relanche() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("skill-a")).unwrap();

        let calls1 = Arc::new(Mutex::new(0));
        let rx = spawn(
            dir.path().to_path_buf(),
            DEBOUNCE,
            listing_recompute(dir.path().to_path_buf(), Arc::clone(&calls1)),
        )
        .unwrap();

        let v1 = recv_at_least(&rx, 1);
        assert_eq!(v1.version, 1);
        assert_eq!(v1.state, vec!["skill-a".to_owned()]);

        // INTERRUPTION : le consommateur lâche son Receiver (watcher interrompu) — les
        // éditions qui suivent sont « perdues » pour toute surveillance en place.
        drop(rx);
        std::fs::create_dir(dir.path().join("skill-b")).unwrap();
        std::fs::write(dir.path().join("skill-b").join("SKILL.md"), "# b pendant l'arrêt").unwrap();

        // RELANCE : nouveau watcher, nouvelle série de versions. L'idempotence porte sur le
        // CONTENU COMPLET livré (remplacement intégral), pas sur un compteur global entre cycles.
        let calls2 = Arc::new(Mutex::new(0));
        let rx2 = spawn(
            dir.path().to_path_buf(),
            DEBOUNCE,
            listing_recompute(dir.path().to_path_buf(), Arc::clone(&calls2)),
        )
        .unwrap();

        let snap = recv_at_least(&rx2, 1);
        assert_eq!(snap.version, 1, "chaque cycle repart à v1 — le bootstrap répare sur la vérité courante");
        // Réparation : les éditions de la période d'arrêt sont là dès le premier snapshot,
        // état COMPLET relu du disque (skill-b a été créé PENDANT l'arrêt, jamais vu vivant).
        assert_eq!(snap.state, vec!["skill-a".to_owned(), "skill-b".to_owned()]);
    }

    /// E03-REQ-02 / REMPLACEMENT IDEMPOTENT (« le snapshot vN suivant remplace l'état affiché ») :
    /// trois rafales successives ne sont PAS consommées (affichage figé simulé), puis drain
    /// tardif avec la politique du produit : remplacer si version > appliquée, état ENTIER.
    /// Le dernier état livré est exactement la vérité disque courante ; les versions traversent
    /// le channel en ordre strictement croissant ; chaque rafale isolée par quiétude n'a déclenché
    /// qu'UN recompute (bootstrap + 3) — pas de rattrapage par diffs, pas de file à rejouer.
    #[test]
    fn drain_tardif_remplace_par_le_dernier_vn_integral() {
        let dir = tempfile::tempdir().unwrap();
        std::fs::create_dir(dir.path().join("skill-a")).unwrap();

        let calls = Arc::new(Mutex::new(0));
        let rx = spawn(
            dir.path().to_path_buf(),
            DEBOUNCE,
            listing_recompute(dir.path().to_path_buf(), Arc::clone(&calls)),
        )
        .unwrap();

        // Bootstrap consommé normalement (l'affichage initial a bien eu lieu).
        let v1 = recv_at_least(&rx, 1);
        assert_eq!(v1.version, 1);

        // AFFICHAGE FIGÉ SIMULÉ : trois rafales isolées par quiétude (poll + debounce), aucune
        // consommée entre-temps — le consumer retient l'état v1 pendant tout ce temps.
        let quiescence = DEBOUNCE * 2 + POLL_INTERVAL;
        std::fs::create_dir(dir.path().join("skill-b")).unwrap();
        std::thread::sleep(quiescence);
        std::fs::write(dir.path().join("skill-a").join("edit.md"), "édition en figé").unwrap();
        std::thread::sleep(quiescence);
        std::fs::create_dir(dir.path().join("skill-c")).unwrap();
        std::thread::sleep(quiescence);

        // DRAIN TARDIF : tout ce qui est déjà livré, dans l'ordre du channel.
        let mut recus: Vec<Snapshot<Vec<String>>> = Vec::new();
        while let Ok(s) = rx.recv_timeout(Duration::from_millis(200)) {
            recus.push(s);
        }
        assert_eq!(recus.len(), 3, "une rafale par écriture isolée — v2, v3, v4");

        // Chaque snapshot livré est la vérité DISQUE courante à sa prise, pas un delta :
        // v2 porte déjà l'état complet après la première écriture seule.
        assert_eq!(recus[0].state, vec!["skill-a".to_owned(), "skill-b".to_owned()]);

        // Versions strictement croissantes à travers le channel (ordre du flux garanti).
        let versions: Vec<u64> = recus.iter().map(|s| s.version).collect();
        assert!(
            versions.windows(2).all(|w| w[1] > w[0]),
            "versions strictement croissantes, reçu : {versions:?}"
        );

        // Politique du produit (celle de bmad-ui update()) : remplacer si version > appliquée.
        let mut displayed = v1.state.clone();
        let mut applied_version = v1.version;
        for s in &recus {
            if s.version > applied_version {
                displayed = s.state.clone(); // remplacement INTÉGRAL — jamais d'addition de diffs
                applied_version = s.version;
            }
        }
        assert_eq!(
            displayed,
            vec!["skill-a".to_owned(), "skill-b".to_owned(), "skill-c".to_owned()],
            "après réparation, l'affichage porte la vérité disque courante entière"
        );
        assert_eq!(applied_version, 4);

        // Un recompute par rafale : bootstrap + les trois rafales retenues.
        let total = *calls.lock().unwrap();
        assert_eq!(total, 4, "recompute attendu : bootstrap + un par rafale, jamais par event");
    }

    /// ERREUR_RACINE (matrice) : répertoire absent au spawn — pas de panic, `spawn` signale
    /// l'inactivité par None (le log stderr explicite est la trace exigée par le plan).
    #[test]
    fn racine_absente_inerte_sans_panic() {
        let absent = std::env::temp_dir().join(format!("bmad-watch-absent-{}", std::process::id()));

        let calls = Arc::new(Mutex::new(0));
        let rx = spawn(absent.clone(), DEBOUNCE, listing_recompute(absent, Arc::clone(&calls)));

        assert!(rx.is_none(), "surveillance impossible → None, jamais panique");
        assert_eq!(*calls.lock().unwrap(), 0, "aucun recompute sans surveillance armée");
    }
}
