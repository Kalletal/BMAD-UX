//! Backlog 16 — mémoire du root projet : `~/.config/bma-studio/projet.toml`, HORS du repo du
//! projet ouvert (décision Gilles 2026-12-19, cohérente avec le non-goal programme « écriture
//! hors racine projet »). REQ-01/17/23 de la story.
//!
//! Discipline du module : le CŒUR (parser/serializer) est PUR et testé ; les fonctions
//! disque acceptent un chemin injecté (tests sur répertoire temporaire zéro-dépendance —
//! règle bmad-ui : pas de crate tempfile, idiome `std::env::temp_dir()` + compteur comme
//! `documents_view`). Le RÉUTOIRE de base est celui des Réglages (`reglages::base_config`) —
//! PAS le serializer plat de `config.toml` : un `enregistrer()` des Réglages réécrirait
//! `config.toml` sans le champ root (Design Notes du plan). (Historique : ce module citait
//! l'asymétrie guillemets du parser config comme deuxième raison — clause fausse depuis le
//! correctif du bug backlog 5, 2026-12-28 : le serializer n'a jamais quoté les valeurs et le
//! parser strippe désormais une paire de guillemets identiques environnants.)

use std::path::{Path, PathBuf};

/// Clés du fichier mémoire — contrat FIGÉ (Design Notes du plan) :
/// `racine = <chemin brut>` + `projet_nouveau = true|false`.
const CLE_RACINE: &str = "racine";
const CLE_PROJET_NOUVEAU: &str = "projet_nouveau";

/// La mémoire du root : le dossier retenu + l'intention « nouveau projet » (REQ-17).
#[derive(Clone, Debug, PartialEq, Eq)]
pub struct MemoireProjet {
    /// Root du projet ouvert — persisté TEL QUE CHOISI (brut, jamais citée : un chemin avec
    /// espaces se relit intact parce que le parser prend tout ce qui suit le premier `=`).
    pub racine: PathBuf,
    /// Intention d'établir l'arborescence initiale du dossier pour les agents (REQ-17) :
    /// posé à « Créer le projet ici », effacé à « Ouvrir ce dossier » (REQ-18). Support HORS
    /// repo — jamais un fichier marqueur dans le projet (interdit REQ-15). Sa consommation
    /// (scaffolding) est le chantier séparé de la décision 2 du handoff.
    pub projet_nouveau: bool,
}

/// Chemin du fichier mémoire (`<base config>/bma-studio/projet.toml`) ; `None` si aucune base
/// résoluble (ni XDG_CONFIG_HOME ni HOME) — l'app continue sans persistance (log explicite
/// appelant), même politique que [`super::reglages::chemin_config`].
pub fn chemin_memoire() -> Option<PathBuf> {
    Some(super::reglages::base_config()?.join("bma-studio").join("projet.toml"))
}

/// Parser défensif : lignes `cle = valeur`, `#` commentaires, guillemets environnants strippés
/// à la lecture (un fichier écrit à la main ou par un autre outil ne casse pas la mémoire).
/// Clé inconnue → ignorée (compatibilité forward, même esprit que le parser des Réglages).
/// `racine` absente/vide → `None` (pas de mémoire exploitable) ; `projet_nouveau` absent →
/// `false` (défaut : reprise d'un projet existant, jamais une intention inventée).
pub fn parser(contenu: &str) -> Option<MemoireProjet> {
    let mut racine: Option<PathBuf> = None;
    let mut projet_nouveau = false;
    for ligne in contenu.lines() {
        let ligne = ligne.trim();
        if ligne.is_empty() || ligne.starts_with('#') {
            continue;
        }
        let Some((cle, valeur)) = ligne.split_once('=') else { continue };
        let cle = cle.trim();
        // Valeur TELLE QUE LUE jusqu'en fin de ligne (les `=` et `#` d'un chemin survivent),
        // puis strip défensif des guillemets environnants appariés.
        let valeur = strip_guillemets(valeur.trim());
        match cle {
            CLE_RACINE if !valeur.is_empty() => racine = Some(PathBuf::from(valeur)),
            CLE_PROJET_NOUVEAU => projet_nouveau = matches!(valeur, "true" | "1" | "oui"),
            _ => {} // ligne inconnue : compatibilité forward — n'écrase jamais un champ connu.
        }
    }
    let racine = racine?;
    Some(MemoireProjet { racine, projet_nouveau })
}

/// Strippe une paire de guillemets identiques environnants (`"x"` → `x`) — défensif lecture
/// seule ; l'écriture n'quote JAMAIS (voir [`serialiser`]).
fn strip_guillemets(v: &str) -> &str {
    if v.len() >= 2 {
        let bytes = v.as_bytes();
        let premier = bytes[0];
        let dernier = bytes[bytes.len() - 1];
        if (premier == b'"' && dernier == b'"') || (premier == b'\'' && dernier == b'\'') {
            return &v[1..v.len() - 1];
        }
    }
    v
}

/// Sérialisation BRUTE sans guillemets : `racine = <chemin>` sur une ligne (le parser prend
/// tout ce qui suit le premier `=`, espaces compris). En-tête commenté — le fichier reste
/// lisible d'un `cat` (INV-3 : la mémoire est inspectable, jamais un store opaque).
pub fn serialiser(racine: &Path, projet_nouveau: bool) -> String {
    format!(
        "# BMAStudio — mémoire du projet ouvert (hors du repo du projet, décision 2026-12-19).\n\
         # Clôturer un projet efface ce fichier ; « Créer le projet ici » pose projet_nouveau.\n\
         {CLE_RACINE} = {}\n\
         {CLE_PROJET_NOUVEAU} = {}\n",
        racine.display(),
        projet_nouveau,
    )
}

/// Chargement depuis un chemin injecté : absent/illisible/corrompu → `None`, sans bruit
/// (même esprit EDGE_CORRUPT_FILE que les Réglages : jamais d'écriture silencieuse de réparation).
pub fn charger_de(chemin: &Path) -> Option<MemoireProjet> {
    parser(&std::fs::read_to_string(chemin).ok()?)
}

/// Lecture pure de la mémoire réelle (REQ-01/02) : absent/illisible/corrompu → `None`.
/// Le boot passe par [`charger_valide`] (D1 : root existant uniquement) ; cette variante
/// reste l'API de lecture du module (tâche 1 du plan), couverte par les tests.
#[allow(dead_code)] // usage hors tests : le boot passe par `charger_valide` (D1).
pub fn charger() -> Option<MemoireProjet> {
    charger_de(&chemin_memoire()?)
}

/// D1 (décision Gilles 2026-12-27) — mémoire lue ET validée : root existant (répertoire)
/// uniquement. Absent/corrompu/root introuvable (déplacé/supprimé depuis la dernière session)
/// → `None` : traité comme « pas de mémoire », le panneau bloquant gagne. L'app n'ouvre jamais
/// un root inexistant ; la validation converge toujours vers une ouverture.
pub fn charger_valide_de(chemin: &Path) -> Option<MemoireProjet> {
    let memoire = charger_de(chemin)?;
    memoire.racine.is_dir().then_some(memoire)
}

/// [`charger_valide_de`] sur le chemin réel.
pub fn charger_valide() -> Option<MemoireProjet> {
    charger_valide_de(&chemin_memoire()?)
}

/// Écriture (création du répertoire si absent) — REQ-01. Ne touche JAMAIS le repo ouvert :
/// le chemin est résolu hors projet par construction ([`super::reglages::base_config`]).
/// Échec (XDG absente, droits) → l'appelant garde le panneau intact avec une ligne d'erreur
/// typée et la mémoire non effacée (matrice REQ-01 gelée — revue step-04, F-A).
pub fn enregistrer_de(chemin: &Path, racine: &Path, projet_nouveau: bool) -> std::io::Result<()> {
    if let Some(parent) = chemin.parent() {
        std::fs::create_dir_all(parent)?;
    }
    std::fs::write(chemin, serialiser(racine, projet_nouveau))
}

/// REQ-23 — « Clôturer le projet » efface IMMÉDIATEMENT la mémoire du root. Idempotent :
/// fichier absent = `Ok(())` (rien à effacer, même résultat visible).
pub fn effacer_de(chemin: &Path) -> std::io::Result<()> {
    match std::fs::remove_file(chemin) {
        Ok(()) => Ok(()),
        Err(e) if e.kind() == std::io::ErrorKind::NotFound => Ok(()),
        Err(e) => Err(e),
    }
}

// --- Tests : cœur pur + disque sur répertoire temporaire zéro-dépendance -------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Répertoire temporaire unique par test (compteur + pid — règle bmad-ui : pas de tempfile ;
    /// même idiome que les writes temporaires de `documents_view`).
    fn rep_temporaire(nom: &str) -> PathBuf {
        static COMPTEUR: std::sync::atomic::AtomicU32 = std::sync::atomic::AtomicU32::new(0);
        let n = COMPTEUR.fetch_add(1, std::sync::atomic::Ordering::Relaxed);
        let dir = std::env::temp_dir().join(format!(
            "bmad-memoire-projet-{}-{}-{}",
            std::process::id(),
            nom,
            n
        ));
        std::fs::create_dir_all(&dir).expect("répertoire temporaire créé");
        dir
    }

    fn chemin_temp(nom: &str) -> PathBuf {
        rep_temporaire(nom).join("projet.toml")
    }

    /// Aller-retour serializer/parser : le root relu est ÉGAL au root écrit — y compris avec
    /// espaces, `=` et `#` dans le chemin (le parser prend tout ce qui suit le premier `=`).
    #[test]
    fn aller_retour_racine_avec_espaces_et_symboles() {
        let racine = PathBuf::from("/home/gilles/Mes Projets/projet=a#b");
        let brut = serialiser(&racine, true);
        let lu = parser(&brut).expect("mémoire relue");
        assert_eq!(lu.racine, racine, "le chemin brut survit à l'aller-retour");
        assert!(lu.projet_nouveau, "l'intention nouveau projet survit");

        let brut_ouvert = serialiser(&racine, false);
        let lu_ouvert = parser(&brut_ouvert).expect("mémoire relue");
        assert_eq!(lu_ouvert.racine, racine);
        assert!(!lu_ouvert.projet_nouveau, "« Ouvrir ce dossier » efface l'intention (REQ-18)");
    }

    /// Parser défensif : guillemets environnants strippés à la lecture, commentaire `#` sauté,
    /// ligne inconnue ignorée (compatibilité forward), `racine` vide → pas de mémoire.
    #[test]
    fn parser_defensif_guillemets_commentaires_inconnus() {
        let contenu = "\
# commentaire
serveur_inconnu = valeur
racine = \"/home/gilles/Bureau\"
projet_nouveau = true";
        let lu = parser(contenu).expect("mémoire relue malgré guillemets");
        assert_eq!(lu.racine, PathBuf::from("/home/gilles/Bureau"));
        assert!(lu.projet_nouveau);

        assert!(parser("racine = \nprojet_nouveau = true").is_none(), "racine vide → None");
        assert!(parser("").is_none(), "fichier vide → None");
        assert!(parser("projet_nouveau = true").is_none(), "racine absente → None");
    }

    /// `projet_nouveau` absent → `false` (défaut : jamais une intention inventée — INV-2).
    #[test]
    fn projet_nouveau_defaut_faux() {
        let lu = parser("racine = /tmp/x").expect("mémoire relue");
        assert!(!lu.projet_nouveau);
    }

    /// REQ-01/23 — cycle disque complet sur chemin injecté : enregistrer → charger → effacer
    /// → absent (idempotent). L'écriture crée le répertoire parent si absent.
    #[test]
    fn cycle_disque_enregistrer_charger_effacer() {
        let dir = rep_temporaire("cycle");
        let chemin = dir.join("sous").join("projet.toml"); // parent absent : création exigée.
        let racine = PathBuf::from("/home/gilles/Documents/ProjetsAI/BMAD-UX");

        assert!(charger_de(&chemin).is_none(), "avant écriture : pas de mémoire");
        enregistrer_de(&chemin, &racine, true).expect("écriture mémoire");
        let lu = charger_de(&chemin).expect("mémoire chargée après écriture");
        assert_eq!(lu.racine, racine);
        assert!(lu.projet_nouveau);

        effacer_de(&chemin).expect("effacement");
        assert!(charger_de(&chemin).is_none(), "après clôture : plus de mémoire (REQ-23)");
        effacer_de(&chemin).expect("effacer deux fois = idempotent (fichier absent = Ok)");
    }

    /// D1 — `charger_valide_de` : root existant → Some ; root supprimé/déplacé → None
    /// (« pas de mémoire », le panneau bloquant gagne) ; fichier corrompu → None.
    #[test]
    fn charger_valide_root_introuvable_est_pas_de_memoire() {
        let dir = rep_temporaire("d1");
        let chemin = chemin_temp("d1");

        // Root existant (le répertoire temporaire lui-même fait foi).
        enregistrer_de(&chemin, &dir, false).expect("écriture");
        assert!(charger_valide_de(&chemin).is_some(), "root existant → mémoire valide");

        // Root introuvable : on efface le dossier racine pointé → D1 converge vers None.
        let racine_supprimee = dir.join("projet-supprime");
        std::fs::create_dir(&racine_supprimee).expect("dossier créé");
        enregistrer_de(&chemin, &racine_supprimee, false).expect("écriture");
        std::fs::remove_dir(&racine_supprimee).expect("dossier supprimé (déplacé côté disque)");
        assert!(
            charger_valide_de(&chemin).is_none(),
            "root introuvable → traité comme « pas de mémoire » (D1)"
        );

        // Fichier corrompu (pas de clé racine) → None.
        std::fs::write(&chemin, "n'importe quoi = ?").expect("écriture corrompue");
        assert!(charger_valide_de(&chemin).is_none(), "corrompu → None");
    }

    /// REQ-01 — le chemin mémoire vit DANS la base de config utilisateur, JAMAIS dans un repo :
    /// `bma-studio/projet.toml` à côté de `config.toml` des Réglages (réutoire partagé).
    #[test]
    fn chemin_memoire_voit_hors_repo_a_cote_de_config() {
        // Sans injection d'environnement, le chemin réel doit être sous la base config — et
        // distinct de config.toml (un `enregistrer()` des Réglages ne peut pas l'écraser).
        // Revue step-04 (F-S) : assertions UNCONDITIONNELLES — un `if let` silencieux passerait
        // vert sans rien vérifier si la base config ne se résolvait pas.
        let chemin = chemin_memoire().expect("base config résolue (HOME défini dans tout environnement de test)");
        let nom = chemin.file_name().unwrap_or_default().to_string_lossy().into_owned();
        assert_eq!(nom, "projet.toml");
        let parent = chemin.parent().unwrap();
        assert!(parent.ends_with("bma-studio"), "répertoire bma-studio : {parent:?}");
        assert_ne!(chemin, super::super::reglages::chemin_config().unwrap_or_default());
    }
}