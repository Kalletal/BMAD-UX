//! E03-REQ-04/05/06 — chrome de navigation clavier du cockpit : rail d'activités 64 px,
//! primitive overlay intra-fenêtre avec pile Esc, et navigation au clavier (Ctrl+K/Ctrl+B
//! câblés pour la nav, Tab/cycles, focus ring 2 px accent visuel partout).
//!
//! Séparation assumée : TOUTE la sémantique de pile/focus/ouverture vit dans des fonctions PURES
//! testables plus bas (matrice gelée du plan) ; les fonctions `dessiner_*` ne font que peindre
//! cet état avec les idiomes validés au gate P1 (`TipState`, `pressed_scale`, tokens racine).

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// --- Tokens du comp rail (`dashboard-native.html`) -------------------------------------------

/// Largeur contractuelle du rail d'activités (EXPERIENCE.md v2 : 64 px — décision Gilles
/// 2026-12-16). Le panneau porte la valeur en points comme STATUSBAR_HEIGHT côté racine ; les
/// allocations internes suivent l'idiome existant (`× pixels_per_point`).
pub const RAIL_WIDTH: f32 = 64.0;

const ITEM_SIZE: f32 = 42.0; // comp `.ritem{width/height:42px}`
const ITEM_RADIUS: f32 = 11.0; // comp `.ritem{border-radius:11px}`
const RAIL_GAP: f32 = 5.0; // comp `.rail{gap:5px}`
const RAIL_PAD_TOP: f32 = 12.0; // comp `.rail{padding:12px 0}`
const ICON_BOX: f32 = 19.0; // comp `.ritem svg{width/height:19px}` — viewBox 16×16
pub(crate) const FOCUS_RING_W: f32 = 2.0; // EXPERIENCE.md « focus ring accent discret 2 px »

/// `--softacc` : fond actif des items rail (comp `.ritem.on`) — token racine `ACCENT_SOFT`
/// (DESIGN.md `accent-soft: rgba(90,162,255,.13)`, plan « dégradés conformes mockup »).
fn softacc() -> Color32 {
    super::ACCENT_SOFT
}

// --- Définition des items (comp markup rail) ----------------------------------------------------

/// Contenu du panneau placeholder D2 : une couche flottante honnête — ni état ni contenu inventé.
#[derive(Clone, Copy)]
pub struct VueAttente {
    pub titre: &'static str,
    pub corps: &'static str,
}

struct RailItemDef {
    /// Astuce du tooltip custom (nom + rôle/état HONNÊTE — jamais de compteur fictif, INV-2).
    astuce: &'static str,
    /// `None` = pas de placeholder D2 : Table ronde = cockpit permanent (sélection seule) ;
    /// Réglages = fenêtre flottante RÉELLE branchée à part (E05-REQ-01, `Couche::Reglages`).
    attente: Option<VueAttente>,
}

pub const TABLE_RONDE: usize = 0;
pub const SKILLS: usize = 1;
pub const AGENTS: usize = 2;
pub const SPRINT: usize = 3;
// Rail nu (story « Rail nu, invitation chez soi », REQ-01) : l'item Sessions a été RETIRÉ —
// six entrées au total, aucun emplacement fantôme. La table ronde porte les dots vivants (INV-2).
pub const DOCUMENTS: usize = 4;
pub const REGLAGES: usize = 5;

/// Ordre exact du comp rail ; Réglages en DERNIER (ancré en bas — `rspacer` flex).
fn items() -> &'static [RailItemDef] {
    &[
        RailItemDef {
            astuce: "Table ronde — cockpit permanent, intact sous les couches",
            attente: None, // Table ronde = la vue permanente ; jamais remplacée (matrice gelée).
        },
        RailItemDef {
            // E14-REQ-03 : la couche SKILLS ouvre le catalogue RÉEL en panneau flottant (corps
            // extrait de la surface d'origine — lignes, scroll, erreur typée E02-REQ-05) ; le
            // placeholder D2 n'est plus peint (le corps réel route dans `dessiner_couches`).
            astuce: "Skills & Workflows · catalogue réel — panneau flottant au-dessus du dashboard",
            attente: Some(VueAttente {
                titre: "Skills & Workflows",
                // Corps mort depuis E14 : le shell route SKILLS vers `peindre_catalogue_panneau`
                // et ce texte n'est jamais peint — il décrit donc l'archie actuelle, pas un « à venir ».
                corps: "Catalogue réel du projet — peint en panneau flottant par le shell (E14-REQ-03).",
            }),
        },
        RailItemDef {
            astuce: "Agents · roster complet — écran à venir",
            attente: Some(VueAttente {
                titre: "Agents",
                corps: "Écran à venir — cette couche se posera au-dessus du cockpit permanent.",
            }),
        },
        RailItemDef {
            astuce: "Sprint · Epics — écran à venir",
            attente: Some(VueAttente {
                titre: "Sprint · Epics",
                corps: "Écran à venir — cette couche se posera au-dessus du cockpit permanent.",
            }),
        },
        RailItemDef {
            // Slice E04-REQ-03 (S2) : contenu réel — `_bmad-output/` en direct du disque.
            astuce: "Documents · _bmad-output/ lu directement du disque",
            attente: Some(VueAttente {
                titre: "Documents",
                corps: "Panneau à venir — cette couche se posera au-dessus du cockpit permanent.",
            }),
        },
        RailItemDef {
            // E05-REQ-01 (slice S1 réglages) : la fenêtre flottante réelle rejoint la pile via
            // `Couche::Reglages` — `attente` reste `None` (ce n'est plus un placeholder D2),
            // l'ouverture est traitée spécifiquement dans `ouvrir_couche`.
            astuce: "Réglages · fenêtre flottante — configuration du serveur d'inférence",
            attente: None,
        },
    ]
}

pub const NB_ITEMS: usize = 6; // rail nu (REQ-01) : six entrées, ni bouton Sessions ni slot fantôme.

// --- État de navigation (pile Esc + focus + rail repliable) ---------------------------------------

/// Une couche de la pile overlay — dessinée AU-DESSUS du cockpit permanent sans jamais le
/// remplacer ; le haut de pile (`last()`) se referme en premier à Échap.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Couche {
    /// Panneau placeholder D2 — index dans [`items`].
    Attente(usize),
    /// Palette Ctrl+K : placeholder honnête de navigation (recherche réelle = phase ultérieure).
    Palette,
    /// E05-REQ-01 — fenêtre flottante Réglages (config inférence figée + bandeau SearXNG —
    /// switch CONSOMMÉ depuis E13 S1 via le miroir `ConfigurerMcp`) : se pose AU-DESSUS du
    /// cockpit, jamais à sa place ; Esc la referme comme toute la pile.
    Reglages,
    /// E06-REQ-01 — panneau chat natif (epic chat streaming fenêtre) : se pousse AU-DESSUS de la
    /// pile (cascade native +30,+26 par profondeur) ; Esc referme le chat d'abord et rend la pile
    /// dessous intacte. Géométrie dédiée 720×min(600,84vh) clamp 94vw.
    Chat,
    /// E10-REQ-01 — preview partagée empilée AU-DESSUS du chat quand un lien de bulle vise un
    /// fichier du projet (contrat V2 [ADOPTED]) : géométrie panneau partagé 680×540
    /// (`PANNEAU_W/H`) ; `Esc` referme d'abord l'aperçu et rend le chat avec son fil intact.
    Apercu,
    /// Backlog 16 — panneau projet « ouvrir / créer / clôturer » (story 16) : premier lancement
    /// strictement BLOQUANT (ni ✕ ni Échap interne — seule sortie le bouton fenêtre, REQ-03),
    /// en session ré-ouvrable via « Clôturer le projet » (✕/Échap annulent, REQ-24). Géométrie
    /// comp `.modal` : ~640 px centrés à 46 % de la hauteur ; ne se pop JAMAIS au backdrop ni
    /// au clic hors carte (le scrim absorbe sans fermer — contrat comp).
    PanneauProjet,
}

/// Élément-focus de la navigation clavier — le focus ring 2 px accent l'entoure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stop {
    Rail(usize),
    ChampPalette,
    /// E08 S4 (ligne clavier V8, finding IA-1) — bouton de décision « Approuver l'écrasement » /
    /// « Approuver la mise à jour » du bandeau d'approbation. `Stop` n'est NI la pile `Couche`
    /// NI le vocabulaire des dots (tous deux gelés) : un simple élément-focus du cycle Tab.
    BoutonApprouver,
    /// E08 S4 (ligne clavier V8) — bouton de décision « Refuser » du bandeau d'approbation.
    BoutonRefuser,
}

#[derive(Clone, Copy)]
struct TweenRail {
    debut: std::time::Instant,
    de: f32,
    vers: f32,
}

/// Glissement comp `.app{transition:... .3s cubic-bezier(.4,0,.2,1)}` — décision D1.
const RAIL_SLIDE_S: f32 = 0.3;

/// E14-REQ-04 — fermeture en cours (CLOSE_ANY_WINDOW) : au pop, la pose COURANTE est
/// snapshotée puis la couche est peinte NON-INTERACTIVE pendant 200 ms en reverse depuis
/// cette pose (continuité si le pop tombe en pleine ouverture), sans jamais affecter la
/// couche dessous (la pile réelle est déjà poppée). `profondeur` = position de cascade au
/// moment du pop (la fermeture garde sa place visuelle d'origine).
#[derive(Clone, Copy)]
struct CoucheFermeture {
    couche: Couche,
    profondeur: usize,
    /// E14 S2 (BH1/E2) — compteur unique attribué au pop : la pile est renumérotée après
    /// chaque pop, une `profondeur` figée pourrait collisionner avec l'ids d'une couche
    /// maintenant à cette profondeur. Cet uid discrimine l'espace d'ids (`d_fermeture`).
    uid: u64,
    pose_depart: super::FacePopPose,
    debut: std::time::Instant,
}

/// État complet du chrome de navigation — la sémantique vit ici (testée), pas dans le rendu.
#[derive(Default)]
pub struct NavState {
    /// Icône sous la pastille active ; suit la sélection (clic/Enter).
    pub selection: usize,
    /// Pile Esc — `last()` = couche du dessus. Vide = cockpit nu.
    pub couches: Vec<Couche>,
    /// E14-REQ-04 — horodatage d'ouverture PAR couche (parallèle à `couches`, alimenté
    /// exclusivement par [`NavState::pousser`] et ses dérivés) : chaque couche empilée porte
    /// SON propre instant — deux couches ouvertes = deux ouvertures indépendantes.
    ouvert_at: Vec<std::time::Instant>,
    /// E14-REQ-04 — fermetures reverse en cours (snapshot au pop), purgées à terme par
    /// `dessiner_couches`.
    fermetures: Vec<CoucheFermeture>,
    /// E14 S2 (BH1/E2) — compteur d'uids de fermeture (attribution stricte au pop).
    prochain_uid_fermeture: u64,
    /// Focus clavier courant (None = aucune navigation clavier encore entamée).
    pub focus: Option<Stop>,
    /// Rail replié ? (Ctrl+B — décision D1 : idiome comp « hidden-side ».) Cible du tween.
    rail_cachee: bool,
    tween: Option<TweenRail>,
    /// Machine à états du tooltip rail — réutilise l'idiome P1 (délai ~150 ms, jamais OS).
    astuce_rail: super::TipState,
    /// E08 S4 (ligne clavier V8) — attente d'approbation destructrice pendante ET panneau chat
    /// au-dessus ? Posé par le shell chaque frame ; les deux stops de décision n'entrent dans le
    /// cycle QUE pendant cette attente (jamais de stop fantôme sur un bandeau invisible).
    approbation_attendue: bool,
}

impl NavState {
    fn cible_facteur(&self) -> f32 {
        if self.rail_cachee { 0.0 } else { 1.0 }
    }

    /// Échelle de largeur courante du rail [0..1] — échantillonnée par frame pour le glissement.
    pub fn facteur_rail(&self, now: std::time::Instant) -> f32 {
        match self.tween {
            None => self.cible_facteur(),
            Some(t) => facteur_tween(&t, now),
        }
    }

    /// Le glissement tourne-t-il encore ? (l'appelant arme le repaint — idioome immediate-mode.)
    pub fn rail_en_mouvement(&self, now: std::time::Instant) -> bool {
        self.tween
            .map(|t| now.duration_since(t.debut).as_secs_f32() < RAIL_SLIDE_S)
            .unwrap_or(false)
    }

    /// D1 — Ctrl+B : replie/déplie le rail (idiome comp validé gate P1). L'animation part de la
    /// pose COURANTE : un re-toggle en cours de route repart sans à-coup, comme un `transition`.
    pub fn basculer_rail(&mut self, now: std::time::Instant) {
        let courant = self.facteur_rail(now);
        self.rail_cachee = !self.rail_cachee;
        self.tween = Some(TweenRail { debut: now, de: courant, vers: self.cible_facteur() });
    }

    /// Clic/Enter sur une icône : sélection (la pastille active suit TOUJOURS), plus ouverture du
    /// placeholder éventuel — qui s'empile AU-DESSUS, y compris si la même vue est déjà au sommet
    /// (matrice gelée). E05-REQ-01 : Réglages ouvre sa fenêtre réelle — INSTANCE UNIQUE : aucun
    /// second `Reglages` n'est poussé, même si la fenêtre est déjà dans la pile sous une autre
    /// couche (atteignable au clavier : Tab jusqu'à l'icône rail + Enter avec la palette dessus).
    /// Table ronde (`attente: None`) : sélection seule.
    pub fn ouvrir_couche(&mut self, i: usize) {
        if i == REGLAGES {
            if !self.couches.contains(&Couche::Reglages) {
                self.pousser(Couche::Reglages);
            }
        } else if items().get(i).and_then(|d| d.attente).is_some() {
            self.pousser(Couche::Attente(i));
        }
        self.selection = i;
    }

    /// E14-REQ-04 — push CENTRALISÉ de la pile : chaque couche porte SON horodatage
    /// d'ouverture à sa poussée (pile empilée = ouvertures indépendantes). TOUT push passe
    /// par ici (rail, palette, chat, Réglages, dashboard) — un `couches.push` direct
    /// laisserait la couche sans horodatage et hors signature.
    pub fn pousser(&mut self, couche: Couche) {
        self.couches.push(couche);
        self.ouvert_at.push(std::time::Instant::now());
    }

    /// Push si la couche est absente de la pile (anti-doublon de Réglages/Chat/Sprint) —
    /// sémantique identique aux `contains` + push d'origine, avec horodatage.
    pub fn pousser_si_absent(&mut self, couche: Couche) {
        if !self.couches.contains(&couche) {
            self.pousser(couche);
        }
    }

    /// Retire TOUTE instance de `couche` puis la repousse AU-DESSUS avec un horodatage NEUF
    /// (idiome Aperçu du shell : la réouverture rejoue sa signature).
    pub fn remonter(&mut self, couche: Couche) {
        while let Some(pos) = self.couches.iter().position(|c| *c == couche) {
            self.couches.remove(pos);
            self.ouvert_at.remove(pos);
        }
        self.pousser(couche);
    }

    /// E14-REQ-04 — pose d'ouverture COURANTE à la profondeur `d` : échantillonnée depuis
    /// l'horodatage PROPRE de la couche (chaque couche de la pile a la sienne). Sans
    /// horodatage (push direct hors `pousser` — tests uniquement), la couche est considérée
    /// fraîchement ouverte : jamais de panique, jamais de pose inventée.
    fn pose_ouverture(&self, d: usize, maintenant: std::time::Instant) -> super::FacePopPose {
        let debut = self.ouvert_at.get(d).copied().unwrap_or(maintenant);
        super::fp_open_at(debut.elapsed().as_secs_f32())
    }

    /// Un tween tourne-t-il encore (ouverture d'une couche OU fermeture reverse) ? L'appelant
    /// arme le repaint — idioome immediate-mode.
    pub fn en_mouvement(&self, maintenant: std::time::Instant) -> bool {
        if !self.fermetures.is_empty() {
            return true;
        }
        self.couches.iter().enumerate().any(|(d, _)| {
            let debut = self.ouvert_at.get(d).copied().unwrap_or(maintenant);
            maintenant.duration_since(debut).as_secs_f32() < super::FACEPOP_OPEN_S
        })
    }

    /// E14 S2 (G1) — observateur de l'invariant de sync `couches`/`ouvert_at` : nombre
    /// d'horodatages tenus. Un push qui contourne `pousser` casse cette égalité (le test
    /// VG-A/IA-08 de `documents_view` la pinne). Observateur DE TEST uniquement — `cfg(test)`
    /// pour ne pas traîner de dead_code en build binaire.
    #[cfg(test)]
    pub fn nb_horodatages(&self) -> usize {
        self.ouvert_at.len()
    }

    /// La pile OU une fermeture reverse vit-elle encore ? Le shell n'enlève son Area overlay
    /// (backdrop + couches) que quand les DEUX sont tues — sinon la fermeture serait coupée
    /// au premier frame après le pop.
    pub fn a_des_couches_ou_fermetures(&self) -> bool {
        !self.couches.is_empty() || !self.fermetures.is_empty()
    }

    /// Ctrl+K — ouvre la couche palette ; déjà au sommet ? no-op silencieux (anti-doublon sur
    /// double frappe). La couche reçoit le focus à l'ouverture (contrat du plan).
    pub fn ouvrir_palette(&mut self) {
        if self.couches.last() != Some(&Couche::Palette) {
            self.pousser(Couche::Palette);
        }
        self.focus = Some(Stop::ChampPalette);
    }

    /// Esc / ✕ / clic backdrop — referme UNIQUEMENT la couche du dessus ; pile vide = no-op
    /// (aucun effet sur le catalogue). E14-REQ-04 : le pop AMORCE la fermeture reverse 200 ms
    /// depuis la pose snapshot au pop (la couche continue de se peindre non-interactive au
    /// terme de la pile réelle déjà poppée). Si la palette ferme, son champ-focus n'existe
    /// plus → focus libéré.
    pub fn pop_couche(&mut self) {
        let maintenant = std::time::Instant::now();
        if let Some(couche) = self.couches.pop() {
            let profondeur = self.couches.len(); // position de cascade AVANT pop.
            let pose_depart = self.pose_ouverture(profondeur, maintenant);
            let uid = self.prochain_uid_fermeture;
            self.prochain_uid_fermeture += 1;
            self.ouvert_at.pop();
            self.fermetures.push(CoucheFermeture { couche, profondeur, uid, pose_depart, debut: maintenant });
        }
        if self.focus == Some(Stop::ChampPalette) && !self.couches.contains(&Couche::Palette) {
            self.focus = None;
        }
    }

    /// Pop SANS signature — réservé à la machine interne de la palette après copie : son
    /// propre tween de fermeture 150 ms (mouvement hors signature conservé) reste le seul
    /// exit ; un reverse 200 ms par-dessus serait redondant (boundary E14 S2).
    pub fn pop_couche_sans_signature(&mut self) {
        self.couches.pop();
        self.ouvert_at.pop();
        if self.focus == Some(Stop::ChampPalette) && !self.couches.contains(&Couche::Palette) {
            self.focus = None;
        }
    }

    /// Ordre des éléments-focus pour Tab/cycles : icônes rail (si le rail est visible — cible,
    /// pas l'animation), puis les deux
    /// boutons de décision du bandeau d'approbation (UNIQUEMENT pendant l'attente pendante et
    /// panneau chat au-dessus — même borne que le clic : on ne décide jamais à l'aveugle d'un geste
    /// couvert), puis le champ de la palette ouverte (en dernier). Les placeholders texte
    /// n'apportent AUCUN stop : aucune action clavier attachée (Design Notes du plan).
    pub fn ordre_stops(&self) -> Vec<Stop> {
        let mut stops = Vec::new();
        if !self.rail_cachee {
            for i in 0..NB_ITEMS {
                stops.push(Stop::Rail(i));
            }
        }
        if self.approbation_attendue && self.couches.last() == Some(&Couche::Chat) {
            stops.push(Stop::BoutonApprouver);
            stops.push(Stop::BoutonRefuser);
        }
        if self.couches.contains(&Couche::Palette) {
            stops.push(Stop::ChampPalette);
        }
        stops
    }

    /// Tab/Shift+Tab — avance/recule dans le cycle, en boucle ; liste vide = no-op.
    /// Sans focus préalable : Tab entre au PREMIER stop, Shift+Tab au DERNIER (comme un
    /// navigateur qui entre par le haut de la page).
    pub fn avancer_focus(&mut self, backward: bool) {
        let stops = self.ordre_stops();
        if stops.is_empty() {
            return;
        }
        let next = match self.focus.and_then(|f| stops.iter().position(|s| *s == f)) {
            Some(pos) => {
                if backward { (pos + stops.len() - 1) % stops.len() } else { (pos + 1) % stops.len() }
            }
            None => {
                if backward { stops.len() - 1 } else { 0 }
            }
        };
        self.focus = Some(stops[next]);
    }

    /// E08 S4 — branchement nav↔approbation par le shell (chaque frame). À toute fin d'attente
    /// (décision, `TourFini`/`TourAnnule`/`TourErreur`, fermeture du chat) les deux stops
    /// disparaissent du cycle ; un focus posé sur l'un d'eux est libéré — jamais un focus périmé.
    pub fn set_approbation_attendue(&mut self, attendu: bool) {
        self.approbation_attendue = attendu;
        if !attendu {
            self.relacher_focus_decision();
        }
    }

    /// E08 S4 (finding F7 — réconciliation des deux systèmes de focus) — le composeur focusé
    /// egui EST la saisie réelle : l'anneau ne reste jamais sur un bouton de décision pendant
    /// qu'il l'est. Le geste `Entrée` lui appartient (gel composer : « saisie permise, `Entrée`
    /// ignorée ») et AUCUNE décision ne part « pendant la saisie » (INV-1 — exigence Gilles
    /// 2026-12-23). Miroir de Tab (qui relâche le composeur — `tab_cycle_anneau` dans main.rs) :
    /// la saisie relâche l'anneau. Un focus posé ailleurs dans le cycle est intact.
    pub fn relacher_focus_decision(&mut self) {
        if matches!(self.focus, Some(Stop::BoutonApprouver) | Some(Stop::BoutonRefuser)) {
            self.focus = None;
        }
    }

    /// Survol d'une icône rail ce frame — machine à états du tooltip, idiome P1 (`TipState`).
    pub fn astuce_survolee(&mut self, i: Option<usize>, maintenant: std::time::Instant) {
        match i {
            Some(k) if self.astuce_rail.hovered != Some(k) => {
                self.astuce_rail.hovered = Some(k);
                self.astuce_rail.since = maintenant;
            }
            None => self.astuce_rail.hovered = None,
            _ => {}
        }
    }

    /// Icône dont le délai de tooltip est ÉCHU (Some) — l'appelant dessine le popup.
    pub fn astuce_eue(&self, maintenant: std::time::Instant) -> Option<usize> {
        let h = self.astuce_rail.hovered?;
        if maintenant.duration_since(self.astuce_rail.since).as_secs_f64() >= super::TOOLTIP_DELAY_S
        {
            Some(h)
        } else {
            None
        }
    }

    /// Attente restante avant affichage du tooltip en cours (répaint différé — idioome catalogue).
    pub fn attente_astuce(&self, maintenant: std::time::Instant) -> Option<std::time::Duration> {
        if self.astuce_rail.hovered.is_none() || self.astuce_eue(maintenant).is_some() {
            return None;
        }
        let reste = super::TOOLTIP_DELAY_S - self.astuce_rail.since.elapsed().as_secs_f64();
        Some(std::time::Duration::from_secs_f64(reste.max(0.0) + 0.008))
    }
}

/// Pose du glissement .3 s à un instant t — cubic-bezier(.4,0,.2,1) (courbe comp), bornes exactes
/// aux deux extrémités. Fonction pure : les tests verrouillent t≤0 → `de`, t≥durée → `vers`.
fn facteur_tween(t: &TweenRail, now: std::time::Instant) -> f32 {
    let u = ((now - t.debut).as_secs_f32() / RAIL_SLIDE_S).clamp(0.0, 1.0);
    let e = super::css_bezier(u, 0.4, 0.0, 0.2, 1.0);
    t.de + (t.vers - t.de) * e
}

// --- Données de lignes ledger (rescan) — le panneau Sessions qui les peignait est retiré ---------
//
// Deux sources, deux rôles (Design Notes du plan) : le ledger prouve le PASSÉ (terminée /
// non clôturée, totaux, fil relu — `bmad_core::resume_session`) ; `Vivacite`/`SessionCreee`
// prouvent le PRÉSENT (handle ouverte — INV-2 : l'UI ne devine jamais). Une ligne n'est « live »
// que si la vivacité contient le handle dont le `SessionCreee` a donné l'id du fichier.

/// Statut d'une ligne Sessions — vocabulaire E06-REQ-03 (dots E03 + convention vert = done).
#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum StatutSession {
    /// Le moteur tient un handle ouverte pour cette conversation (preuve : événements `Vivacite`).
    Vivante,
    /// `session_end` APRÈS le dernier `session_start` — « Session terminée » (vert statique).
    Terminee,
    /// Pas de clôture (crash, app tuée) — « non clôturée » (FAINT).
    NonCloturee,
}

/// Une ligne de ledger relue du disque (INV-3) — le panneau Sessions qui la peignait est retiré
/// (story « Rail nu ») ; la donnée survit (rescan honnête, tests).
pub struct LigneSession {
    /// Id de session = racine du fichier `.jsonl` (clé de la vivacité et de la reprise).
    pub id: String,
    /// Nom d'affichage résolu du roster (« Winston — arbitrage moteur » ; repli : le code).
    /// Résolu par [`rescanner_ledgers`] (contrat conservé) ; son lecteur de peinture (le panneau
    /// Sessions) est retiré par la story « Rail nu, invitation chez soi » 2026-12-28 — la suite
    /// le pinnne toujours (rescan honnête), d'où l'allow ciblé.
    #[allow(dead_code)]
    pub nom: String,
    /// Résumé pur lu du ledger (`bmad_core::resume_session`).
    pub resume: bmad_core::ResumeSession,
}

/// E09-REQ-07 — pont clé↔id d'une session vivante à preuve (AD-18 : généralisation UI sans
/// redesign moteur). `cle` = clé de panneau (nouvelle conversation = [`super::chat::SESSION_CLE`],
/// ligne reprise = l'id de SON ledger) ; `id` = nom du fichier ledger donné par `SessionCreee`.
/// Les dots lisent `id` ; la vivacité et les snapshots lisent `cle` (Design Notes du plan).
#[derive(Debug, Clone, PartialEq, Eq)]
pub struct SessionVivante {
    pub cle: String,
    pub id: String,
}

/// Statut pur d'une ligne : live ⇔ la vivacité À N porte une entrée dont l'id est celui du
/// fichier (AD-5/INV-2 — seul un événement moteur fait basculer ; chaque dot lit SA clé,
/// E09-REQ-08) ; sinon lecture du ledger (`session_end` après start).
pub fn statut_session(ligne: &LigneSession, vivantes: &[SessionVivante]) -> StatutSession {
    if vivantes.iter().any(|v| v.id == ligne.id) {
        StatutSession::Vivante
    } else if ligne.resume.close == bmad_core::Cloture::Terminee {
        StatutSession::Terminee
    } else {
        StatutSession::NonCloturee
    }
}

/// Couleur du dot d'une ligne (et du dot rail) — vocabulaire des dots E03 + convention vert =
/// done de DESIGN.md : accent pulsé = travail vivant prouvé, vert statique = prouvé/sain, FAINT
/// statique = pas de preuve (INV-2). Fonction pure, testée.
pub fn couleur_dot_session(statut: StatutSession) -> Color32 {
    match statut {
        StatutSession::Vivante => super::ACCENT,
        StatutSession::Terminee => super::GREEN,
        StatutSession::NonCloturee => super::FAINT,
    }
}

/// Séparateur de milliers (« 16 384 ») — PROMU `pub(crate)` par E11 S2 (consolidation plutôt que
/// duplication) : réutilisé par les knobs de compactage de [`crate::reglages`].
pub(crate) fn miles(n: usize) -> String {
    let brut = n.to_string();
    let mut out = String::new();
    for (k, c) in brut.chars().rev().enumerate() {
        if k > 0 && k % 3 == 0 {
            out.insert(0, ' ');
        }
        out.insert(0, c);
    }
    out
}

/// Rescanner le ledger du disque (INV-3 : lecture directe, jamais de store) : une ligne par
/// fichier `.jsonl`, résumé pur `bmad_core::resume_session`, nom d'affichage résolu depuis le
/// roster ; tri du plus récent au plus ancien (`ts` du premier `session_start`). Fichier illisible
/// : ligne honnête (résumé vide), jamais de panic.
pub fn rescanner_ledgers(racine: &std::path::Path, roster: &[bmad_core::Membre]) -> Vec<LigneSession> {
    let dossier = racine.join("_bmad-output").join("chat");
    let Ok(entrees) = std::fs::read_dir(&dossier) else {
        return Vec::new(); // dossier absent (ledger vide) : état vide contractuel.
    };
    let mut lignes = Vec::new();
    for entree in entrees.flatten() {
        let chemin = entree.path();
        if chemin.extension().and_then(|e| e.to_str()) != Some("jsonl") {
            continue;
        }
        let id = chemin.file_stem().map(|s| s.to_string_lossy().into_owned()).unwrap_or_default();
        let brut = std::fs::read_to_string(&chemin).unwrap_or_default();
        let resume = bmad_core::resume_session(&id, &bmad_core::lire_lignes(&brut));
        let nom = roster
            .iter()
            .find(|m| m.code == resume.agent)
            .map(|m| {
                if m.title.is_empty() {
                    m.name.clone()
                } else {
                    format!("{} — {}", m.name, m.title)
                }
            })
            .unwrap_or_else(|| resume.agent.clone());
        lignes.push(LigneSession { id, nom, resume });
    }
    lignes.sort_by(|a, b| {
        b.resume.date.cmp(&a.resume.date).then_with(|| b.id.cmp(&a.id))
    });
    lignes
}

// --- Rendu du rail ------------------------------------------------------------------------------

fn pt(c: egui::Pos2, x: f32, y: f32, s: f32) -> egui::Pos2 {
    c + egui::vec2((x - 8.0) * s, (y - 8.0) * s) // viewBox 16×16 centré sur le centre rendu.
}

/// Tracé filaire des 7 icônes du comp rail (viewBox 16×16, stroke-width 1.7) — MÊME famille
/// app-drawn que les icônes de fenêtre P1 : traits et cercles, rien d'autre (contrat « pas de
/// nouvelle famille visuelle »). Les courbes du comp sont échantillonnées en polylines.
fn dessiner_icone(painter: &egui::Painter, c: egui::Pos2, idx: usize, color: Color32, s: f32) {
    let stroke = Stroke::new(1.7 * s, color);
    match idx {
        // Table ronde : cercle central + quatre assises (comp `.ritem` markup).
        TABLE_RONDE => {
            for &(x, y, r) in &[
                (8.0f32, 8.0, 2.4), (3.0, 8.0, 1.5), (13.0, 8.0, 1.5), (8.0, 3.0, 1.5),
                (8.0, 13.0, 1.5),
            ] {
                painter.circle_stroke(pt(c, x, y, s), r * s, stroke);
            }
        }
        // Skills & Workflows : trois cartes + signe plus.
        SKILLS => {
            for &(x0, y0) in &[(2.0f32, 2.0), (9.0, 2.0), (2.0, 9.0)] {
                let r = Rect::from_two_pos(pt(c, x0, y0, s), pt(c, x0 + 5.0, y0 + 5.0, s));
                painter.rect_stroke(
                    r,
                    CornerRadius::same((1.0 * s).round() as u8),
                    stroke,
                    egui::StrokeKind::Middle,
                );
            }
            polyline(painter, &[pt(c, 9.0, 11.5, s), pt(c, 14.0, 11.5, s)], stroke);
            polyline(painter, &[pt(c, 11.5, 9.0, s), pt(c, 11.5, 14.0, s)], stroke);
        }
        // Agents : tête + épaules (les cubiques CSS du comp, échantillonnées).
        AGENTS => {
            painter.circle_stroke(pt(c, 5.5, 5.5, s), 2.3 * s, stroke);
            let e1 = cubique(
                pt(c, 1.8, 13.0, s), pt(c, 2.2, 10.5, s), pt(c, 3.8, 9.2, s), pt(c, 5.5, 9.2, s));
            let e2 = cubique(
                pt(c, 5.5, 9.2, s), pt(c, 7.2, 9.2, s), pt(c, 9.0, 10.5, s), pt(c, 9.4, 13.0, s));
            polyline(painter, &e1, stroke);
            polyline(painter, &e2, stroke);
            painter.circle_stroke(pt(c, 11.5, 6.0, s), 1.8 * s, stroke);
        }
        // Sprint : trois barres de kanban.
        SPRINT => {
            for &(x, h) in &[(1.5f32, 9.0), (6.3, 12.0), (11.1, 7.0)] {
                let r = Rect::from_two_pos(pt(c, x, 2.0, s), pt(c, x + 3.4, 2.0 + h, s));
                painter.rect_stroke(
                    r,
                    CornerRadius::same((1.0 * s).round() as u8),
                    stroke,
                    egui::StrokeKind::Middle,
                );
            }
        }
        // Documents : feuille à coin pli (coins arrondis du comp approximés en biseau).
        DOCUMENTS => {
            polyline(
                painter,
                &[
                    pt(c, 9.0, 1.8, s), pt(c, 4.5, 1.8, s), pt(c, 3.0, 3.3, s), pt(c, 3.0, 12.7, s),
                    pt(c, 4.5, 14.2, s), pt(c, 11.5, 14.2, s), pt(c, 13.0, 12.7, s), pt(c, 13.0, 5.8, s),
                    pt(c, 9.0, 1.8, s),
                ],
                stroke,
            );
            polyline(painter, &[pt(c, 9.0, 1.8, s), pt(c, 9.0, 6.0, s)], stroke);
            polyline(painter, &[pt(c, 9.0, 6.0, s), pt(c, 13.0, 6.0, s)], stroke);
        }
        // Réglages : trois curseurs à poignées (tracés repris tels quels du comp).
        REGLAGES => {
            polyline(painter, &[pt(c, 2.0, 5.0, s), pt(c, 9.0, 5.0, s)], stroke);
            polyline(painter, &[pt(c, 13.0, 5.0, s), pt(c, 14.0, 5.0, s)], stroke);
            polyline(painter, &[pt(c, 2.0, 8.0, s), pt(c, 3.0, 8.0, s)], stroke);
            polyline(painter, &[pt(c, 7.0, 8.0, s), pt(c, 14.0, 8.0, s)], stroke);
            polyline(painter, &[pt(c, 2.0, 11.0, s), pt(c, 6.0, 11.0, s)], stroke);
            polyline(painter, &[pt(c, 10.0, 11.0, s), pt(c, 14.0, 11.0, s)], stroke);
            for &(x, y) in &[(11.0f32, 5.0), (5.0, 8.0), (8.0, 11.0)] {
                painter.circle_stroke(pt(c, x, y, s), 1.8 * s, stroke);
            }
        }
        _ => {}
    }
}

/// Chaîne de segments reliés — jointures rondes portées par le `stroke` appelant.
fn polyline(painter: &egui::Painter, pts: &[egui::Pos2], stroke: Stroke) {
    for w in pts.windows(2) {
        painter.line_segment([w[0], w[1]], stroke);
    }
}

/// Échantillonne une cubique de Bézier CSS en polyline — approximation assumée à l'échelle 19 px ;
/// la famille tracé filaire (idiomes P1) est préservée.
fn cubique(p0: egui::Pos2, c1: egui::Pos2, c2: egui::Pos2, p1: egui::Pos2) -> Vec<egui::Pos2> {
    (0..=8u32)
        .map(|k| {
            let t = k as f32 / 8.0;
            let u = 1.0 - t;
            pos2(
                u * u * u * p0.x + 3.0 * u * u * t * c1.x + 3.0 * u * t * t * c2.x + t * t * t * p1.x,
                u * u * u * p0.y + 3.0 * u * u * t * c1.y + 3.0 * u * t * t * c2.y + t * t * t * p1.y,
            )
        })
        .collect()
}

/// Rail d'activités (E03-REQ-04) : rendu complet depuis l'état [`NavState`]. Appelé dans un
/// `SidePanel::left` enregistré entre titlebar et barre de statut (comp `.app` grid 64px|1fr,
/// footer statusbar pleine largeur en dessous). Peinture rognée à la zone courante : pendant le
/// repli D1 les icônes se font rogner par la colonne qui se referme — équivalent visuel du
/// glissement comp (les enfants y passent en `visibility:hidden` pendant la transition).
/// Rail nu (story « Rail nu, invitation chez soi ») : plus de dot Sessions — la vivacité vit
/// dans les dots de la table ronde (INV-2, [`crate::dashboard`]).
pub fn dessiner_rail(ui: &mut egui::Ui, nav: &mut NavState) {
    let p = ui.pixels_per_point();
    let zone = ui.available_rect_before_wrap();
    let painter = ui.painter().with_clip_rect(zone);
    let items = items();

    // Bordure droite pleine hauteur (comp `.rail{border-right:1px solid var(--line)}`), au bord
    // courant de la zone : elle accompagne le glissement du repli D1.
    painter.line_segment(
        [pos2(zone.right() - 0.5 * p, zone.top()), pos2(zone.right() - 0.5 * p, zone.bottom())],
        Stroke::new(p, super::LINE),
    );

    let pas = (ITEM_SIZE + RAIL_GAP) * p;
    let item_px = ITEM_SIZE * p;
    // Rects d'items : séquence verticale centrée depuis le haut ; Réglages ancré EN BAS du rail.
    let mut rects: Vec<Rect> = Vec::with_capacity(items.len());
    for i in 0..items.len() {
        let y_top = if i == items.len() - 1 {
            (zone.bottom() - RAIL_PAD_TOP * p - item_px).max(zone.top())
        } else {
            zone.top() + RAIL_PAD_TOP * p + (i as f32) * pas
        };
        rects.push(Rect::from_min_size(
            pos2(zone.center().x - item_px / 2.0, y_top),
            egui::vec2(item_px, item_px),
        ));
    }

    // Survol détecté ce frame (déclencheur tooltip) ; un seul item à la fois, comme le catalogue.
    let mut survol: Option<usize> = None;
    for (i, _def) in items.iter().enumerate() {
        let rect = rects[i];
        let resp = ui.interact(rect, Id::new(("rail_item", i)), Sense::click());
        if resp.hovered() {
            survol = Some(i);
        }

        // États comp : hover fond P2/icône TEXT ; actif (.on) fond softacc/icône ACCENT. État
        // pressé contractuel (scale .98, ~60 ms — idiome `pressed_scale` E01 réutilisé).
        let actif = nav.selection == i;
        if actif || resp.hovered() {
            let s = super::pressed_scale(
                ui, Id::new(("rail_item", i)).with("press"), resp.is_pointer_button_down_on());
            let shrink = Rect::from_center_size(rect.center(), rect.size() * (if s >= 1.0 { 1.0 } else { s }));
            painter.rect_filled(
                shrink,
                CornerRadius::same((ITEM_RADIUS * p).round() as u8),
                if actif { softacc() } else { super::P2 },
            );
        }

        let couleur = if actif {
            super::ACCENT
        } else if resp.hovered() {
            super::TEXT
        } else {
            super::MUTED // comp `.ritem{color:var(--muted)}` au repos.
        };
        let s_press = ui
            .data(|d| d.get_temp::<super::PressAnim>(Id::new(("rail_item", i)).with("press")))
            .as_ref()
            .map(super::press_anim_scale)
            .unwrap_or(1.0);
        dessiner_icone(&painter, rect.center(), i, couleur, p * ICON_BOX / 16.0 * s_press);

        // Pastille active (comp `.ritem.on::after`) : pilule 14×3 `linear-gradient(90deg,
        // var(--deep), var(--glow))` sous l'icône courante — elle suit `nav.selection`, donc clic
        // ET Enter ; jamais la vue dessous n'est remplacée. Dégradé réel via [`crate::degrade`]
        // (plan « dégradés conformes mockup » — l'aplati #46AFEC est supprimé).
        if actif {
            let w = 14.0 * p;
            let h = 3.0 * p;
            let pill = Rect::from_min_size(
                pos2(rect.center().x - w / 2.0, rect.bottom() + RAIL_GAP * p * 0.5),
                egui::vec2(w, h),
            );
            crate::degrade::peindre_lineaire(
                ui.ctx(),
                &painter,
                pill,
                90.0,
                super::ACCENT_DEEP,
                super::ACCENT_GLOW,
                h / 2.0, // pilule : rayon = h/2.
                crate::degrade::BLANC,
            );
        }

        // Focus ring clavier (E03-REQ-06) : accent 2 px autour de l'élément-focus courant.
        if nav.focus == Some(Stop::Rail(i)) {
            painter.rect_stroke(
                rect.expand(FOCUS_RING_W * p),
                CornerRadius::same(((ITEM_RADIUS + FOCUS_RING_W) * p).round() as u8),
                Stroke::new(FOCUS_RING_W * p, super::ACCENT),
                egui::StrokeKind::Middle,
            );
        }

        if resp.clicked() {
            nav.ouvrir_couche(i); // sélection + placeholder éventuel (Table ronde/Réglages : rien).
            ui.ctx().request_repaint();
        }
    }

    // --- Tooltip custom rail : idiome P1 réutilisé — délai ~150 ms, popup peint par l'app,
    // jamais OS. Position comp `[data-tip]` du rail : à DROITE de l'icône (+12 px), centrée.
    let maintenant = std::time::Instant::now();
    nav.astuce_survolee(survol, maintenant);
    if let Some(echeue) = nav.astuce_eue(maintenant) {
        let texte = items[echeue].astuce.to_owned();
        dessiner_astuce_rail(ui, rects[echeue], &texte);
    } else if let Some(attente) = nav.attente_astuce(maintenant) {
        // Pointeur immobile : aucune frame ne suivrait — réveiller juste pour le délai.
        ui.ctx().request_repaint_after(attente);
    }
}

/// Popup du tooltip rail — mêmes tokens que `draw_tooltip_custom` (comp `[data-tip]`) mais posé à
/// DROITE de l'icône et centré verticalement comme le fait le comp CSS pour le rail ; clampé dans
/// le viewport. Entièrement peint par l'app : aucun tooltip OS (`on_hover_text` jamais utilisé).
fn dessiner_astuce_rail(ui: &mut egui::Ui, icone: Rect, texte: &str) {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(texte.to_owned(), egui::FontId::new(11.0, egui::FontFamily::Proportional), super::TEXT)
    });
    let size = galley.size() + egui::vec2(22.0 * p, 10.0 * p); // padding comp 5×11
    let screen = ui.ctx().screen_rect();
    let x = (icone.right() + 12.0 * p).min(screen.max.x - size.x - 4.0 * p);
    let y = (icone.center().y - size.y / 2.0).clamp(screen.min.y + 4.0 * p, screen.max.y - size.y - 4.0 * p);
    let popup = Rect::from_min_size(pos2(x, y), size);

    // Le popup vit À DROITE de la colonne du rail : le painter du panneau est rogné au rect du
    // panneau (egui `panel.rs` — « If we overflow, don't do so visibly »), donc on clone et on
    // REMPLACE le clip au screen_rect — même mécanisme que le backdrop des couches et le face-pop.
    let mut painter = ui.painter().clone();
    painter.set_clip_rect(screen);

    // Ombre du comp omise comme pour le tooltip catalogue (pas de flou egui — approximation actée).
    painter.rect_filled(popup, CornerRadius::same((8.0 * p).round() as u8), super::P2);
    painter.rect_stroke(
        popup,
        CornerRadius::same((8.0 * p).round() as u8),
        Stroke::new(p, super::LINE),
        egui::StrokeKind::Middle,
    );
    let text_pos = pos2(popup.min.x + 11.0 * p, popup.min.y + (popup.size().y - galley.size().y) / 2.0);
    painter.galley(text_pos, galley, super::TEXT);
}

// --- Rendu des couches (primitive overlay + pile Esc) ----------------------------------------------

const COUCHE_H: f32 = 190.0; // hauteur de carte — gabarit placeholder uniforme D2.
const CASCADE_X: f32 = 30.0; // décalage par profondeur : la pile reste LISIBLE empilée.
const CASCADE_Y: f32 = 26.0;

fn carte_geom(screen: Rect, profondeur: usize, p: f32) -> Rect {
    let base_w = (440.0 * p).min(screen.width() * 0.92); // gabarit compact, sous celui du face-pop : ce n'est pas sa signature modale.
    let center = screen.center() + egui::vec2(CASCADE_X * p, CASCADE_Y * p) * profondeur as f32;
    Rect::from_center_size(center, egui::vec2(base_w, COUCHE_H * p))
}

/// Géométrie par couche : les vues à contenu réel — Sprint (E04-REQ-02), Documents
/// (slice S2 E04-REQ-03/04) — occupent les dimensions du comp validé (`sprint-panel-drilldown.html`,
/// min(680,92vw) × min(540,86vh)) ; les placeholders D2 restants gardent leur gabarit compact.
/// Même cascade (la pile reste lisible empilée), même ancrage centré.
fn geom_couche(screen: Rect, profondeur: usize, p: f32, couche: Couche) -> Rect {
    let center = screen.center() + egui::vec2(CASCADE_X * p, CASCADE_Y * p) * profondeur as f32;
    match couche {
        // Gabarit commun des panneaux à contenu réel (Sprint S1 ; Documents S2 ;
        // catalogue flottant E14).
        Couche::Attente(i) if i == SPRINT || i == DOCUMENTS || i == SKILLS => Rect::from_center_size(
            center,
            egui::vec2(
                (super::tickets_view::PANNEAU_W * p).min(screen.width() * 0.94),
                (super::tickets_view::PANNEAU_H * p).min(screen.height() * 0.86),
            ),
        ),
        // E10-REQ-03 — palette Ctrl+K sur données réelles : gabarit DÉDIÉ min(560,92vw) ×
        // min(480,72vh) (plan) — ni le gabarit compact des placeholders D2, ni celui des
        // panneaux partagés ; la peinture délègue à `palette::peindre_palette`.
        Couche::Palette => Rect::from_center_size(
            center,
            egui::vec2(
                (super::palette::PALETTE_W * p).min(screen.width() * 0.92),
                (super::palette::PALETTE_H * p).min(screen.height() * 0.72),
            ),
        ),
        // E05-REQ-01/08 — fenêtre Réglages : géométrie du comp approuvé regfloat.png
        // (décision OQ1, 2026-12-21) : min(1560px,98vw) × min(840px,90vh) avec clamp écran d'après
        // le CSS ; les autres panneaux gardent PANNEAU_W/H (constantes partagées non touchées).
        Couche::Reglages => Rect::from_center_size(
            center,
            egui::vec2((1560.0 * p).min(screen.width() * 0.98), (840.0 * p).min(screen.height() * 0.90)),
        ),
        // E06-REQ-01 — panneau chat : géométrie dédiée du contrat (EXPERIENCE § Panneau chat) :
        // 720 × min(600, 84vh), clamp écran min(94vw) — jamais de hors-écran ; les panneaux
        // partagés gardent 680×540 (constantes non touchées).
        Couche::Chat => Rect::from_center_size(
            center,
            egui::vec2((720.0 * p).min(screen.width() * 0.94), (600.0 * p).min(screen.height() * 0.84)),
        ),
        // E10-REQ-01 — preview partagée : géométrie panneau partagé 680×540 (constantes
        // `PANNEAU_W/H` non touchées), même gabarit que Sprint/Documents.
        Couche::Apercu => Rect::from_center_size(
            center,
            egui::vec2(
                (super::tickets_view::PANNEAU_W * p).min(screen.width() * 0.94),
                (super::tickets_view::PANNEAU_H * p).min(screen.height() * 0.86),
            ),
        ),
        // Backlog 16 — panneau projet : comp `.modal` (`left:50%;top:46%;translate(-50%,-50%);
        // width:640px;max-width:calc(100% - 80px)`) — centré en X, centré en Y à 46 % de la
        // hauteur d'écran, largeur 640 clampée écran−80 (jamais hors écran). PAS de cascade :
        // le panneau projet est UNIQUE (un empilement casserait le contrat modal).
        Couche::PanneauProjet => Rect::from_center_size(
            pos2(screen.center().x, screen.top() + screen.height() * 0.46),
            egui::vec2(
                (super::panneau_projet::LARGEUR * p).min((screen.width() - 80.0 * p).max(320.0 * p)),
                (super::panneau_projet::HAUTEUR * p).min(screen.height() * 0.90),
            ),
        ),
        _ => carte_geom(screen, profondeur, p),
    }
}

// --- EtatSessions : réduit à la vivacité (story « Rail nu, invitation chez soi ») -------------------
//
// Le panneau Sessions et son sélecteur inline ont été RETIRÉS : `EtatSessions` ne porte plus que
// les sessions VIVANTES à preuve moteur (`vivantes`) — alimentées uniquement par les événements
// moteur (`maj_vivantes`, INV-2) et consommées par les dots de la table ronde et le chat.

/// État des sessions : les N sessions vivantes À PREUVE — une entrée par handle ouverte
/// ([`SessionVivante`], pont clé→id), alimentée UNIQUEMENT par les événements moteur
/// (`SessionCreee`/`Vivacite` via [`maj_vivantes`] — INV-2 : l'UI ne devine jamais, et ne
/// décrémente jamais sans preuve).
#[derive(Default)]
pub struct EtatSessions {
    pub vivantes: Vec<SessionVivante>,
}

/// Gestes de TOUTE la pile remontés au shell (dispatch main.rs) : ping Réglages + ✕ (hérités
/// E05), panneau chat (E06). Le shell ne fait que traduire en [`bmad_engine::EngineCommand`] ou
/// en gestes de pile — logique métier interdite dans bmad-ui. (Story « Rail nu, invitation chez
/// soi » : les gestes du panneau Sessions — nouvelle conversation, agent choisi, retour, clic
/// ligne — ont disparu avec le panneau.)
#[derive(Debug, Default)]
pub struct GestesPile {
    pub clic_ping: bool,
    /// ✕ d'un panneau (Réglages ou chat) — pop du haut de pile, comme Esc.
    pub fermer: bool,
    /// E07-REQ-04 — « Évaluer le modèle » de la carte gate (Réglages) : le shell lance le
    /// harnais S1 via `gate::lancer_evaluation` (config construite depuis l'`EtatReglages` en mémoire).
    pub clic_evaluer: bool,
    /// « Envoyer » du chat : texte du composer.
    pub envoyer: Option<String>,
    pub envoyer_parts: Vec<bmad_engine::PartEnvoyee>,
    pub envoyer_images: Vec<super::chat::ImageJointe>,
    /// « ■ Arrêter » du chat.
    pub annuler: bool,
    /// « Réessayer » du chat — même tour.
    pub reessayer: bool,
    /// « Ouvrir les Réglages » du bloc vide du chat.
    pub ouvrir_reglages: bool,
    /// Clic carte-suggestion : pré-remplir le composer (+ focus).
    pub prefill: Option<String>,
    /// E08 S4 (AD-13/V8) — « Approuver l'écrasement »/« Approuver la mise à jour » du bandeau
    /// d'approbation : décision positive (l'id émis voyage dans le pont, jamais fabriqué ici).
    pub approuver: bool,
    /// E08 S4 (AD-13/V8) — « Refuser » du bandeau : décision négative.
    pub refuser: bool,
    /// E10-REQ-02 — clic sur un lien markdown d'une bulle ASSISTANTE : cible BRUTE (le shell
    /// résout — preview empilée au-dessus du chat, refus FAINT au fil, ou rien).
    pub lien_bulle: Option<String>,
    /// E12 S2 — clic sur la pilule « Serveurs MCP » (Réglages) : listing local + sondes
    /// (`ExplorerServeursMcp`) à chaque affichage de l'onglet (INV-1).
    pub explorer_mcp: bool,
    /// E12 S2 — « Tester » d'une carte serveur MCP : re-sonde manuelle (`TesterServeurMcp`).
    pub tester_mcp: Option<String>,
    /// E12 S2 — « Connecter » du formulaire inline : (nom, commande TELLE QUE SAISIE) →
    /// `AjouterServeurMcp`.
    pub ajouter_mcp: Option<(String, String)>,
    /// E12 S2 — « Confirmer » de la confirmation de retrait → `RetirerServeurMcp`.
    pub retirer_mcp: Option<String>,
    /// Story 3.2 — clic « ＋ Nouvelle conversation » de l'en-tête du chat (filesystem + état
    /// d'écran au shell, jamais une commande moteur).
    pub nouvelle_conversation: bool,
    /// Story 3.2 — « Effacer la conversation » confirmé (seul le ledger du `session_id` courant).
    pub effacer: bool,
    /// Story 3.2 — « Annuler » du bandeau de confirmation.
    pub annuler_effacement: bool,
}

/// Les couches ouvertes (E03-REQ-05 + placeholders D2 / palette Ctrl+K), peintes APRÈS toute l'UI
/// avec un painter rogné au screen_rect : backdrop atténué du comp `.ovl`, puis UNE carte par
/// couche en cascade — contractuel : les couches dessous et le catalogue restent VISIBLES intacts
/// dessous ; la plus récente est dessinée en dernier (dessus de pile). Le catalogue n'est jamais
/// modifié ni masqué définitivement : refermer la pile restitue exactement l'état dessous.
#[allow(clippy::too_many_arguments)] // pile de couches multi-panneaux : les états par vue restent séparés (discipline E03).
pub fn dessiner_couches(
    ui: &mut egui::Ui,
    screen: Rect,
    nav: &mut NavState,
    mut sprint: Option<&mut super::tickets_view::VueSprint>,
    mut docs_etat: Option<&mut super::documents_view::EtatDocs>,
    docs_disque: &super::documents_view::DocsDisque,
    // Version du dernier snapshot Documents appliqué (INV-3) — propagée au panneau pour la
    // relecture honnête de l'aperçu en place à chaque vN strictement supérieur.
    docs_version: u64,
    racine_projet: &std::path::Path,
    // E05-REQ-01 (slice S1 réglages) — état de la fenêtre Réglages, porté par l'app.
    mut reglages: Option<&mut super::reglages::EtatReglages>,
    // E05-REQ-03/04 (slice S2) — état du ping « Tester la connexion », porté par l'app ; la
    // branche Réglages l'exige au même titre que l'état des champs (deux états d'une fenêtre).
    mut ping: Option<&mut super::ping::EtatPing>,
    // E07-REQ-06 — état de la carte gate capacité, porté par l'app (même fenêtre Réglages).
    mut carte_gate: Option<&mut super::reglages::EtatCarteGate>,
    // E06-REQ-01 — panneau chat natif : état porté par l'app + `modele` LIVE des Réglages (le
    // bloc vide est re-évalué à chaque frame — pas d'impasse périmée) + `budget_calibre` (AD-6 :
    // gate du « · X % du contexte », `None` = masqué par construction). `None` = couche Chat non
    // câblée (impossible via le shell).
    mut chat: Option<(&mut super::chat::EtatChat, String, Option<usize>, bool)>,
    // E10-REQ-01 — cache d'affichage de la preview partagée (couche dédiée `Couche::Aperçu`) :
    // état porté par l'app, rechargé du disque à chaque vN strictement supérieur (INV-3).
    mut apercu: Option<&mut super::documents_view::ApercuCouche>,
    // E10-REQ-03 — état de la palette Ctrl+K sur données réelles, porté par l'app (requalifié à
    // l'ouverture et à chaque vN strictement supérieur) ; `nav` lui est passé pour le pop de la
    // fermeture après copie (~1,1 s puis tween 150 ms).
    mut palette: Option<&mut super::palette::EtatPalette>,
    // E14-REQ-03 — couche SKILLS : le catalogue RÉEL (scan + erreur typée E02-REQ-05) peint en
    // panneau flottant ; le scroll et le tooltip vivent dans l'app (même idiome que la surface
    // d'origine) ; `None` = couche non câblée (impossible via le shell).
    mut catalogue: Option<super::CataloguePanneau>,
    // Backlog 16 — panneau projet : état porté par l'app (modes Bloquant/Cloturer) ; les gestes
    // sont STASHÉS dans l'état (idiom `pending_*` — le shell les draine en tête du frame
    // suivant, après sa déstructuration) ; `None` = couche non câblée.
    mut panneau_projet: Option<&mut super::panneau_projet::EtatPanneauProjet>,
) -> GestesPile {
    // E14-REQ-04 — purge des fermetures terminées AVANT tout : une couche poppée vit encore
    // 200 ms dans `fermetures` (reverse depuis sa pose snapshot), pas dans la pile réelle.
    let maintenant = std::time::Instant::now();
    nav.fermetures
        .retain(|f| maintenant.duration_since(f.debut).as_secs_f32() < super::FACEPOP_CLOSE_S);
    if !nav.a_des_couches_ou_fermetures() {
        return GestesPile::default();
    }
    // Tween en cours (ouverture d'une couche OU fermeture reverse) : redessiner chaque frame —
    // idioome immediate-mode, jamais de timer caché.
    if nav.en_mouvement(maintenant) {
        ui.ctx().request_repaint();
    }
    let mut gestes = GestesPile::default();
    let p = ui.pixels_per_point();

    let n = nav.couches.len();

    // Ordre d'allocation = z-ordre pour egui : `find_closest_within` transe l'égalité de distance
    // par « take the last one = the one on top » (egui 0.31, src/hit_test.rs ; le repli « thin hit »
    // ne vise que ≤ 16 px). Donc : rects des cartes, PUIS backdrop plein écran, PUIS le contenu des
    // panneaux peint ensuite (lignes/fil du Sprint) — un clic sur une ligne gagne donc toujours,
    // et le backdrop bat en retour tout ce qui est dessous dans la pile. L'ancien code allouait le
    // backdrop EN DERNIER : il avalait tous les clics sur le contenu depuis 0.31 (finding Gilles
    // 2026-12-20 — lignes Sprint non cliquables), malgré ce commentaire qui supposait l'inverse.
    // E10-REQ-03 — copie de la pile AVANT la boucle de peinture : la couche Palette délègue à
    // `palette::peindre_palette` qui reçoit `nav` EN MUT (pop de la fermeture après copie) — un
    // emprunt simultané de `nav.couches` pendant la boucle serait impossible autrement.
    let couches: Vec<Couche> = nav.couches.clone();
    // Allocation des rects = GÉOMÉTRIE FINALE (E14-REQ-04 INTERACT_DURING_OPEN) : la couche est
    // interactive dès son premier frame d'ouverture — aucun clic n'est avalé par la pose animée
    // (le transform ne touche que la PEINTURE, jamais le hit-test).
    for (d, couche) in couches.iter().enumerate() {
        let rect = geom_couche(screen, d, p, *couche);
        ui.interact(rect, Id::new(("couche_carte", d)), Sense::click());
    }
    let clic_backdrop = ui.interact(screen, Id::new("couches_backdrop"), Sense::click()).clicked();

    // Copie des fermetures en cours AVANT la closure de peinture (celle-ci emprunte `nav` en
    // mut pour la palette — un emprunt simultané de `nav.fermetures` serait impossible autrement).
    let fermetures: Vec<CoucheFermeture> = nav.fermetures.clone();

    {
        // Peinture après les interactions ci-dessus : painter CLONÉ avec clip REMPLACÉ au
        // screen_rect (`with_clip_rect` INTERSECTE — le même piège documenté côté face-pop E01).
        // Sans ce clone, le backdrop resterait rogné au panneau central et ne couvrirrait ni
        // titlebar, ni rail, ni barre de statut — le comp `.ovl{inset:0}` couvre tout le viewport.
        let mut painter = ui.painter().clone();
        painter.set_clip_rect(screen);

        // Dispatch de peinture d'UNE couche — MÊME corps pour les couches OUVERTES (seule la
        // couche du DESSUS interactive) et les fermetures reverse (toujours non-interactives,
        // E14-REQ-04 CLOSE_ANY_WINDOW). `rect` = rect TRANSFORMÉ par la pose courante ; `nav`
        // passé en paramètre (la palette l'emprunte en mut pour le pop de sa fermeture après copie).
        let mut peindre_couche = |ui: &mut egui::Ui,
                                  d: usize,
                                  couche: Couche,
                                  actif: bool,
                                  rect: Rect,
                                  nav: &mut NavState| {
            match couche {
                // E14-REQ-03 : la couche SKILLS est le catalogue RÉEL en panneau flottant — le
                // corps (lignes du scan, scroll, erreur typée E02-REQ-05, tooltip) vit dans le
                // shell ; SEULE la couche du DESSUS est interactive (pas de navigation invisible).
                Couche::Attente(SKILLS) => {
                    // `as_mut` : le corps vit derrière l'`Option` (plusieurs couches SKILLS peuvent
                    // être empilées — la boucle itère toute la pile) ; les champs se re-empruntent
                    // seuls à travers `&mut` (idiome des autres états de cette pile).
                    if let Some(cat) = catalogue.as_mut() {
                        super::peindre_catalogue_panneau(
                            ui,
                            rect,
                            cat.offset,
                            cat.tip,
                            cat.catalog,
                            actif,
                            d,
                        );
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // Slice E04-REQ-02 : la couche Sprint est le premier panneau à CONTENU RÉEL —
                // elle délègue sa peinture entière au module dédié (drill-down paginé au comp
                // validé). SEULE la couche du DESSUS est interactive (pas de navigation invisible).
                Couche::Attente(SPRINT) => {
                    if let Some(vue) = sprint.as_deref_mut() {
                        super::tickets_view::peindre_panneau(ui, rect, vue, actif);
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // Slice S2 (E04-REQ-03) : la couche Documents délègue sa peinture au module dédié
                // (listing `_bmad-output/` en direct du disque). La liste vit dans l'état de l'app,
                // pas ici — le panneau ne fait que la peindre + porter les clics d'ouverture.
                Couche::Attente(DOCUMENTS) => {
                    // Reborrow (pas de move) : une seule couche Documents peut être au-dessus,
                    // mais la boucle itère sur toute la pile.
                    if let Some(etat) = docs_etat.as_mut() {
                        super::documents_view::peindre_panneau(
                            ui,
                            rect,
                            racine_projet,
                            docs_disque,
                            docs_version,
                            etat,
                            actif,
                            // E06 S2 (bug 3) : profondeur de la couche — discrimine les ids
                            // d'interaction (fil, ligne, corps, thumb) pour que deux couches
                            // Documents empilées ne se volent pas les gestures.
                            d,
                        );
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // E06-REQ-01 — la couche Chat délègue sa peinture entière au module dédié
                // (contrat EXPERIENCE : états K0–K4, règle d'or). SEULE la couche du DESSUS est
                // interactive — mêmes bornes que Sprint/Documents/Réglages.
                Couche::Chat => {
                    if let Some((etat_chat, modele, budget, vision_prouvee)) = chat.as_mut() {
                        // E14-REQ-04 — l'ouverture du chat suit la signature face-pop comme
                        // toute couche : le transform géométrique et le voile de fade sont
                        // portés par le rail.
                        // E14 S2 (G4) — arbitrage du double fade, minimal et tracé : le voile
                        // du rail (BG_DARK, alpha 1−opacity) PORTE le fade ; l'alpha interne
                        // du chat (`teinte`) reste à 1 pendant le tween — fondu des deux
                        // côtés assombrissait le milieu de tween au-delà du contrat. Le
                        // paramètre `tween` subsiste pour le module (tests, fades internes
                        // futurs) ; le shell passe 1.
                        let alpha = 1.0;
                        let retours = super::chat::peindre_chat(
                            ui,
                            rect,
                            etat_chat,
                            &modele,
                            actif,
                            alpha,
                            *budget,
                            nav.focus,
                            *vision_prouvee,
                        );
                        if retours.envoyer.is_some() {
                            gestes.envoyer = retours.envoyer;
                            gestes.envoyer_parts = retours.envoyer_parts;
                            gestes.envoyer_images = retours.envoyer_images;
                        }
                        gestes.annuler |= retours.annuler;
                        gestes.reessayer |= retours.reessayer;
                        gestes.ouvrir_reglages |= retours.ouvrir_reglages;
                        // E08 S4 (AD-13/V8) — décisions du bandeau d'approbation : la pile Esc
                        // et le vocabulaire des couches restent GELÉS (le bandeau est un état du
                        // panneau chat, jamais une `Couche`).
                        gestes.approuver |= retours.approuver;
                        gestes.refuser |= retours.refuser;
                        if retours.prefill.is_some() {
                            gestes.prefill = retours.prefill;
                        }
                        // E10-REQ-02 — clic sur un lien de bulle assistante : la cible BRUTE
                        // remonte au shell (résolution projet/hors projet/externe au même titre
                        // que depuis Documents — contrat V2).
                        if retours.lien.is_some() {
                            gestes.lien_bulle = retours.lien;
                        }
                        if retours.fermer {
                            gestes.fermer = true;
                        }
                        // Story 3.2 — gestes « Nouvelle conversation » : transités tels quels
                        // (le shell les applique en filesystem + état, pont inchangé).
                        gestes.nouvelle_conversation |= retours.nouvelle_conversation;
                        gestes.effacer |= retours.effacer;
                        gestes.annuler_effacement |= retours.annuler_effacement;
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // E10-REQ-01 — la preview partagée empilée au-dessus du chat délègue sa peinture
                // au module Documents (même corps rendu, même discipline de cache vN). SEULE la
                // couche du DESSUS est interactive — mêmes bornes que les autres.
                Couche::Apercu => {
                    if let Some(etat) = apercu.as_deref_mut() {
                        // Le lien cliqué est résolu EN PLACE par la couche (plus de pipeline
                        // mort vers le shell — BH-03/EC-02/EC-06/VG-O1/IA-03).
                        super::documents_view::peindre_apercu_dedie(
                            ui,
                            rect,
                            etat,
                            docs_version,
                            racine_projet,
                            actif,
                            d,
                        );
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // E10-REQ-03 — la couche Palette Ctrl+K délègue sa peinture entière au module
                // dédié (fuzzy sur le snapshot watch, copie `/{slug}`, fermeture après copie).
                // SEULE la couche du DESSUS est interactive — mêmes bornes que les autres.
                Couche::Palette => {
                    if let Some(etat) = palette.as_deref_mut() {
                        super::palette::peindre_palette(ui, rect, etat, actif, nav, d);
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // Backlog 16 — panneau projet (ouvrir/créer/clôturer) : la peinture entière est
                // déléguée au module dédié (contrat comp `modal-ouverture-projet.html`). SEULE la
                // couche du DESSUS est interactive ; les gestes sont stashiés dans l'état du
                // panneau (le shell les draine en tête du frame suivant — idiom `pending_*`).
                Couche::PanneauProjet => {
                    if let Some(etat) = panneau_projet.as_deref_mut() {
                        etat.gestes = super::panneau_projet::peindre_panneau_projet(ui, rect, etat, actif, d);
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                // E05-REQ-01 (slice S1 réglages) : la couche Réglages délègue sa peinture entière
                // au module dédié (contrat figé + persistance). SEULE la couche du DESSUS est
                // interactive — mêmes bornes que Sprint/Documents.
                Couche::Reglages => {
                    if let (Some(etat), Some(ping), Some(carte)) =
                        (reglages.as_deref_mut(), ping.as_deref_mut(), carte_gate.as_deref_mut())
                    {
                        // Slice S3 (E05-REQ-08) : le retour porte le clic ping ET le clic ✕ —
                        // propagé au shell qui pop la pile sur `fermer`. E07-REQ-04 : + le clic
                        // « Évaluer le modèle » de la carte gate (geste INV-1 du harnais S1).
                        let retours = super::reglages::peindre_panneau(
                            ui,
                            rect,
                            etat,
                            ping,
                            carte,
                            actif,
                        );
                        gestes.clic_ping |= retours.clic_ping;
                        gestes.clic_evaluer |= retours.clic_evaluer;
                        gestes.fermer |= retours.fermer;
                        // E12 S2 — merge des gestes de l'onglet « Serveurs MCP » (champs additifs
                        // avec Default : les tests rail existants restent verts sans changement).
                        gestes.explorer_mcp |= retours.explorer_mcp;
                        if retours.tester_mcp.is_some() {
                            gestes.tester_mcp = retours.tester_mcp;
                        }
                        if retours.ajouter_mcp.is_some() {
                            gestes.ajouter_mcp = retours.ajouter_mcp;
                        }
                        if retours.retirer_mcp.is_some() {
                            gestes.retirer_mcp = retours.retirer_mcp;
                        }
                        return;
                    }
                    dessiner_carte(ui, &painter, rect, couche, nav.focus, p);
                }
                _ => dessiner_carte(ui, &painter, rect, couche, nav.focus, p),
            }
        };
        // Backdrop `.ovl` : rgba(8,10,14,.55) — même token que le face-pop E01 (précédent direct).
        // E14 S2 (G3) — quand la pile est vide et que la dernière fermeture reverse tourne
        // encore, l'alpha s'éteint en ease-out sur ses 200 ms : plus de snap pur du voile à
        // zéro (discontinuité visuelle à la purge).
        let alpha_backdrop = if nav.couches.is_empty() && !fermetures.is_empty() {
            let elapsed_max = fermetures
                .iter()
                .map(|f| maintenant.duration_since(f.debut).as_secs_f32())
                .fold(0.0f32, f32::max);
            let u = (elapsed_max / super::FACEPOP_CLOSE_S).clamp(0.0, 1.0);
            0.55 * (1.0 - super::css_bezier(u, 0.0, 0.0, 0.58, 1.0))
        } else {
            0.55
        };
        painter.rect_filled(
            screen,
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(8, 10, 14, (alpha_backdrop * 255.0).round() as u8),
        );
        // Couches OUVERTES en cascade — chaque couche échantillonne SA pose dwPop depuis SON
        // horodatage propre (E14-REQ-04 OPEN_ANY_WINDOW) ; plus récente dessinée en dernier
        // (dessus de pile).
        for (d, couche) in couches.iter().enumerate() {
            let pose = nav.pose_ouverture(d, maintenant);
            let rect_pose = super::rect_transforme(geom_couche(screen, d, p, *couche), &pose);
            peindre_couche(ui, d, *couche, d + 1 == n, rect_pose, nav);
            voile_fade(&painter, rect_pose, pose.opacity, p);
        }
        // Couches en FERMETURE : reverse 200 ms depuis la pose snapshot au pop (SANS élasticité),
        // peint NON-INTERACTIF au-dessus de la pile restante — la pile réelle est déjà poppée,
        // la couche dessous n'est jamais affectée (matrice STACKED).
        for f in &fermetures {
            let u =
                (maintenant.duration_since(f.debut).as_secs_f32() / super::FACEPOP_CLOSE_S).clamp(0.0, 1.0);
            let pose = super::fp_close_pose(f.pose_depart, u);
            let rect_pose = super::rect_transforme(geom_couche(screen, f.profondeur, p, f.couche), &pose);
            // E14 S2 (BH1/E2) — ids discriminés par l'uid de fermeture (espace réservé) :
            // la `profondeur` figée au pop ne sert plus qu'à la GÉOMÉTRIE de cascade.
            peindre_couche(ui, d_fermeture(f.uid), f.couche, false, rect_pose, nav);
            voile_fade(&painter, rect_pose, pose.opacity, p);
        }
    }

    // Clic hors de la carte du DESSUS referme le haut de pile (matrice gelée : « Esc ou clic
    // backdrop ») — mécanisme du backdrop face-pop E01 réutilisé ; réponse capturée plus haut car
    // l'allocation du backdrop a remonté avant la peinture (voir commentaire d'ordre ci-dessus).
    // Garde `n > 0` : pile vide + fermetures seules (reverse en cours) = plus de haut de pile
    // à refermer — le backdrop de transition ne doit rien popper.
    if clic_backdrop && n > 0 {
        // Backlog 16 — le panneau projet ne se pop JAMAIS au backdrop : le scrim du comp absorbe
        // les clics sans fermer (premier lancement = aucune sortie interne, REQ-03 ; Clôturer =
        // ✕/Échap seulement, REQ-24).
        if couches[n - 1] != Couche::PanneauProjet {
            let top_rect = geom_couche(screen, n - 1, p, couches[n - 1]);
            let outside = match ui.ctx().input(|i| i.pointer.latest_pos()) {
                Some(pt) => !top_rect.contains(pt),
                None => false,
            };
            if outside {
                nav.pop_couche();
                ui.ctx().request_repaint();
            }
        }
    }
    gestes
}

/// E14 S2 (BH1/E2) — espace d'ids d'INTERACTION réservé aux fermetures : la pile est
/// renumérotée après chaque pop, donc une `profondeur` figée au pop pourrait collisionner
/// avec l'ids d'une couche maintenant à cette profondeur. Le compteur high (`usize::MAX −
/// uid`) ne collisionne jamais avec une profondeur de pile (bornée par la taille de pile).
fn d_fermeture(uid: u64) -> usize {
    usize::MAX - uid as usize
}

/// E14-REQ-04 — fade sur fond sombre : voile `BG_DARK` d'alpha (1−opacity) AU-DESSUS du rect
/// transformé de la couche pendant son tween — approximation honnête documentée au plan (egui
/// n'a pas d'opacité de groupe) : le cockpit dessous étant sombre, le rendu équivaut à un fade.
/// Radius 14 (`rounded.lg`, E14 S2 G2) — le rayon des panneaux peints : un voile plus rond
/// débordait des coins arrondis du contenu (artefacts d'angle).
fn voile_fade(painter: &egui::Painter, rect: Rect, opacity: f32, p: f32) {
    if opacity >= 1.0 {
        return; // pose de repos : aucun voile — rendu au terme strictement identique au pré-tween.
    }
    let c = super::BG_DARK;
    let a = ((1.0 - opacity).clamp(0.0, 1.0) * 255.0).round() as u8;
    let voile = painter.clone();
    voile.rect_filled(
        rect,
        // E14 S2 (G2) — rayon 14 (`rounded.lg`) : le rayon des panneaux peints ; le voile
        // à 20 débordait des coins arrondis du contenu (artefacts d'angle).
        CornerRadius::same((14.0 * p).round() as u8),
        Color32::from_rgba_unmultiplied(c.r(), c.g(), c.b(), a),
    );
}

/// Une carte de couche : idiom face-pop en plus compact — pastille accent + titre (rangée 1),
/// corps honnête, pied d'aide Échap. Radius 14 (`rounded.lg` DESIGN.md) : le radius 20 du
/// face-pop est la signature « chose qui vient vers toi », réservée à elle (DESIGN.md Shapes).
fn dessiner_carte(
    ui: &egui::Ui,
    painter: &egui::Painter,
    rect: Rect,
    couche: Couche,
    focus: Option<Stop>,
    p: f32,
) {
    let r = CornerRadius::same((14.0 * p).round() as u8);
    painter.rect_filled(rect, r, super::PANEL);
    painter.rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let (titre, corps) = match couche {
        Couche::Attente(i) => match items().get(i).and_then(|d| d.attente) {
            Some(v) => (v.titre, v.corps),
            None => ("Vue", ""), // garde : index hors bornes impossible via le rail lui-même.
        },
        // Palette : repli uniquement si l'état palette n'est pas câblé (impossible via le shell —
        // E10-REQ-03 : la vraie peinture vit dans `palette::peindre_palette`, le placeholder D2
        // a disparu).
        Couche::Palette => ("Palette de commandes", "La palette réelle s'ouvre depuis Ctrl+K."),
        // E05-REQ-01 — repli uniquement si l'état Réglages n'est pas câblé (impossible via le
        // shell, qui le passe toujours) : la vraie peinture vit dans `reglages::peindre_panneau`.
        Couche::Reglages => ("Réglages", "Configuration du serveur d'inférence."),
        // E10 — repli uniquement si l'état de la preview dédiée n'est pas câblé (impossible via
        // le shell, qui pousse la couche depuis un clic de lien résolu).
        Couche::Apercu => ("Aperçu", "La preview partagée s'ouvre depuis un lien de conversation."),
        // E06 — repli uniquement si l'état chat n'est pas câblé (impossible via le shell, qui le
        // passe toujours) : la vraie peinture vit dans `chat::peindre_chat`.
        Couche::Chat => ("Conversation", "Le panneau chat natif s'ouvre au-dessus du cockpit."),
        // Backlog 16 — repli uniquement si l'état du panneau projet n'est pas câblé (impossible
        // via le shell, qui le passe toujours) : la vraie peinture vit dans
        // `panneau_projet::peindre_panneau_projet`.
        Couche::PanneauProjet => ("Projet", "Ouvrir ou créer un projet depuis le panneau de démarrage."),
    };

    let pad = 26.0 * p;
    let _ = focus; // le focus ring du champ palette vit dans `palette::peindre_palette` (E10-REQ-03).
    // Rangée 1 : pastille accent + titre (idiome carte face-pop E01).
    let rang1_cy = rect.top() + pad + 8.0 * p;
    painter.circle_filled(pos2(rect.left() + pad, rang1_cy), 6.0 * p, super::ACCENT);
    let g_titre = ui.ctx().fonts(|f| {
        f.layout_no_wrap(titre.to_owned(), egui::FontId::new(15.0, egui::FontFamily::Proportional), super::TEXT)
    });
    painter.galley(pos2(rect.left() + pad + 16.0 * p, rang1_cy - g_titre.size().y / 2.0), g_titre, super::TEXT);

    // Corps honnête sous le titre.
    let y_corps = rang1_cy + 26.0 * p;
    let g_corps = ui.ctx().fonts(|f| {
        f.layout_no_wrap(corps.to_owned(), egui::FontId::new(12.0, egui::FontFamily::Proportional), super::MUTED)
    });
    painter.galley(pos2(rect.left() + pad, y_corps), g_corps, super::MUTED);

    // Pied d'aide : la pile se referme au clavier comme à la comp.
    let aide = "Échap referme · clic hors panneau";
    let g_aide = ui.ctx().fonts(|f| {
        f.layout_no_wrap(aide.to_owned(), egui::FontId::new(10.5, egui::FontFamily::Proportional), super::FAINT)
    });
    painter.galley(
        pos2(rect.right() - pad - g_aide.size().x, rect.bottom() - 14.0 * p - g_aide.size().y),
        g_aide,
        super::FAINT,
    );
}

// --- Tests : lignes PURES de la matrice gelée -----------------------------------------------------

#[cfg(test)]
mod tests_nav {
    use super::*;

    /// E03-REQ-05 / PILE_ESC_DEUX_COUCHES + COUCHE_SUR_CATALOGUE (pile) : chaque pop referme le
    /// DESSUS uniquement, dans l'ordre ; pile vide = no-op silencieux (jamais d'effet catalogue).
    #[test]
    fn pile_esc_referme_le_dessus_seule_et_noop_a_vide() {
        let mut nav = NavState::default();
        nav.ouvrir_couche(SKILLS);
        nav.ouvrir_palette();
        assert_eq!(nav.couches, vec![Couche::Attente(SKILLS), Couche::Palette]);

        nav.pop_couche(); // Esc 1 : la palette (dessus) se referme ; le placeholder reste dessous.
        assert_eq!(nav.couches, vec![Couche::Attente(SKILLS)]);
        assert_ne!(nav.focus, Some(Stop::ChampPalette), "le champ-focus n'existe plus");

        nav.pop_couche(); // Esc 2 : le placeholder se referme ; catalogue nu dessous (intact).
        assert!(nav.couches.is_empty());

        nav.pop_couche(); // Esc 3 hors pile : no-op — aucun panic, aucune couche fantôme.
        assert!(nav.couches.is_empty());
    }

    /// E03-REQ-04 / RAIL_HAPPY (structure) : largeur contractuelle 64 px, SIX icônes dans l'ordre
    /// du comp (rail nu — story « Rail nu, invitation chez soi » REQ-01), Réglages EN DERNIER
    /// (ancré en bas).
    #[test]
    fn rail_structure_selon_comp() {
        assert_eq!(RAIL_WIDTH, 64.0);
        // Contrat tooltips (EXPERIENCE.md « popup custom 150 ms » — même délai que le catalogue).
        assert!((crate::TOOLTIP_DELAY_S - 0.15).abs() < f64::EPSILON);
        let items = items();
        assert_eq!(items.len(), NB_ITEMS);
        // REQ-01 : exactement six entrées — Table ronde, Skills & Workflows, Agents,
        // Sprint · Epics, Documents, Réglages ; ni bouton Sessions ni slot fantôme.
        assert_eq!(NB_ITEMS, 6, "rail nu : six entrées, pas de septième slot");
        assert!(items[TABLE_RONDE].attente.is_none() && items[REGLAGES].attente.is_none());
        assert!(items[SKILLS].attente.is_some() && items[AGENTS].attente.is_some());
        assert!(items[DOCUMENTS].attente.is_some());
        // Aucun astuce ne cite le panneau retiré (REQ-01/REQ-09 : plus de « Sessions » au rail).
        assert!(items.iter().all(|d| !d.astuce.contains("Sessions")));
    }

    /// E03-REQ-05 / D2 — ICONE_RAIL_OUVRE_PLACEHOLDER : Table ronde et Réglages ne font que la
    /// sélection (pastille suit) ; les autres ouvrent leur placeholder ; une ouverture s'empile
    /// AU-DESSUS même si la même vue est déjà au sommet.
    #[test]
    fn icone_rail_selection_et_placeholder_selon_matrice() {
        let mut nav = NavState::default();

        nav.ouvrir_couche(TABLE_RONDE); // cockpit permanent : jamais remplacé par une couche.
        assert!(nav.couches.is_empty());
        assert_eq!(nav.selection, TABLE_RONDE, "la pastille active suit la sélection");

        nav.ouvrir_couche(REGLAGES); // E05-REQ-01 : la fenêtre réelle rejoint la pile.
        assert_eq!(nav.couches, vec![Couche::Reglages]);
        assert_eq!(nav.selection, REGLAGES, "la pastille active suit la sélection");
        nav.ouvrir_couche(REGLAGES); // anti-doublon : pas une deuxième fenêtre empilée.
        assert_eq!(nav.couches, vec![Couche::Reglages]);
        nav.pop_couche(); // Esc : la couche Réglages se referme, catalogue nu dessous.
        assert!(nav.couches.is_empty());

        nav.ouvrir_couche(SKILLS);
        nav.ouvrir_couche(SKILLS); // déjà ouverte en pile → s'empile AU-DESSUS (matrice gelée).
        assert_eq!(nav.couches, vec![Couche::Attente(SKILLS), Couche::Attente(SKILLS)]);
        assert_eq!(nav.selection, SKILLS);

    }

    /// E03-REQ-06 / NAV_100_CLAVIER (ordre et cycles) : rail visible → stops icônes puis champ
    /// palette ; rail replié (D1) → pas de stop rail. Tab/recule cyclent dans les deux sens ;
    /// liste vide = no-op ; première pression sans focus → premier stop.
    #[test]
    fn ordre_focus_et_cycles_complets() {
        let mut nav = NavState::default();

        // Rail visible : 6 icônes (rail nu).
        assert_eq!(nav.ordre_stops().len(), NB_ITEMS);
        nav.avancer_focus(false);
        assert_eq!(nav.focus, Some(Stop::Rail(0)), "premier Tab entre au premier stop");
        for attendu in 1..NB_ITEMS {
            nav.avancer_focus(false);
            assert_eq!(nav.focus, Some(Stop::Rail(attendu)));
        }
        nav.avancer_focus(false); // cycle en boucle.
        assert_eq!(nav.focus, Some(Stop::Rail(0)));
        nav.avancer_focus(true); // Shift+Tab recule en boucle depuis le premier.
        let dernier = NB_ITEMS - 1;
        assert_eq!(nav.focus, Some(Stop::Rail(dernier)));

        // Palette ouverte : le champ suit les icônes dans l'ordre ET reçoit le focus à
        // l'ouverture (contrat « la couche overlay reçoit le focus »).
        nav.ouvrir_palette();
        let stops = nav.ordre_stops();
        assert_eq!(stops.last(), Some(&Stop::ChampPalette));
        assert_eq!(nav.focus, Some(Stop::ChampPalette));
        // Au-delà du champ, le cycle reboucle au premier stop rail.
        nav.avancer_focus(false);
        assert_eq!(nav.focus, Some(Stop::Rail(0)));

        // Ctrl+B (D1) : rail replié → plus aucun stop rail ; le champ palette subsiste seul.
        nav.basculer_rail(std::time::Instant::now());
        let stops = nav.ordre_stops();
        assert_eq!(stops, vec![Stop::ChampPalette]);

        // Liste vide (rail replié + pas de palette) : no-op silencieux.
        let mut nu = NavState { rail_cachee: true, ..NavState::default() };
        nu.avancer_focus(false);
        nu.avancer_focus(true);
        assert_eq!(nu.focus, None);
    }

    /// E08 S4 (ligne clavier V8, finding IA-1) — les deux stops de décision du bandeau
    /// d'approbation : présents UNIQUEMENT pendant l'attente pendante ET panneau chat au-dessus,
    /// positionnés APRÈS les stops rail et AVANT le champ palette ; Tab les atteint ; à toute fin
    /// d'attente (ou chat couvert/pilé) ils disparaissent et un focus posé dessus est libéré.
    #[test]
    fn stops_bandeau_approbation_cycle_et_fin_attente() {
        let bandeau = |stops: &[Stop]| stops.iter().any(|s| matches!(s, Stop::BoutonApprouver | Stop::BoutonRefuser));

        // Pas d'attente : aucun stop bandeau, même chat ouvert.
        let mut nav = NavState::default();
        nav.couches.push(Couche::Chat);
        assert_eq!(nav.ordre_stops().len(), NB_ITEMS);

        // Attente pendante + chat au-dessus : les deux stops après les rail stops.
        nav.set_approbation_attendue(true);
        let mut attendu: Vec<Stop> = (0..NB_ITEMS).map(Stop::Rail).collect();
        attendu.push(Stop::BoutonApprouver);
        attendu.push(Stop::BoutonRefuser);
        assert_eq!(nav.ordre_stops(), attendu, "ordre : rail → décisions → (palette en dernier)");

        // `ChampPalette` en dernier : palette OUVERTE AU-DESSUS du chat → le chat n'est plus
        // au-dessus, les stops bandeau disparaissent (jamais de geste délibéré à l'aveugle).
        nav.ouvrir_palette();
        assert!(!bandeau(&nav.ordre_stops()));
        assert_eq!(nav.ordre_stops().last(), Some(&Stop::ChampPalette));
        nav.pop_couche(); // palette fermée : chat de nouveau au-dessus → les stops reviennent.
        assert!(bandeau(&nav.ordre_stops()));

        // Tab atteint les deux boutons dans le cycle (anneau = focus, activés par le shell).
        nav.focus = Some(Stop::Rail(NB_ITEMS - 1));
        nav.avancer_focus(false);
        assert_eq!(nav.focus, Some(Stop::BoutonApprouver));
        nav.avancer_focus(false);
        assert_eq!(nav.focus, Some(Stop::BoutonRefuser));
        nav.avancer_focus(false); // cycle en boucle : retour au premier stop rail.
        assert_eq!(nav.focus, Some(Stop::Rail(0)));

        // Fin d'attente (décision, TourFini/TourAnnule/TourErreur) : stops retirés et focus
        // périmé libéré — le setter du shell pose cette vérité chaque frame.
        nav.focus = Some(Stop::BoutonRefuser);
        nav.set_approbation_attendue(false);
        assert!(!bandeau(&nav.ordre_stops()));
        assert_eq!(nav.focus, None, "focus libéré — jamais un focus sur un stop disparu");

        // Chat fermé (pile vide) : aucun stop bandeau même en attente « posée ».
        nav.couches.clear();
        nav.set_approbation_attendue(true);
        assert!(!bandeau(&nav.ordre_stops()));

        // Rail replié : les stops bandeau subsistent (les stops rail, eux, disparaissent).
        let mut replie = NavState { rail_cachee: true, ..NavState::default() };
        replie.couches.push(Couche::Chat);
        replie.set_approbation_attendue(true);
        assert_eq!(replie.ordre_stops(), vec![Stop::BoutonApprouver, Stop::BoutonRefuser]);
    }

    /// E08 S4 (finding F7 — réconciliation des deux systèmes de focus) — le miroir de Tab :
    /// composeur engagé (focus egui réel) ⟹ l'anneau quitte le bouton de décision, donc
    /// « pas d'auto-approbation pendant la saisie » est structurel. Un focus rail/None est
    /// intact ; la fin d'attente (setter existant) réutilise le même relâchement.
    #[test]
    fn composeur_engage_relache_le_focus_decision() {
        let mut nav = NavState::default();

        // Anneau sur un bouton de décision → relâché par la saisie réelle.
        nav.focus = Some(Stop::BoutonApprouver);
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, None, "la saisie réelle relâche l'anneau (F7 miroir)");
        nav.focus = Some(Stop::BoutonRefuser);
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, None);

        // Anneau ailleurs (rail, palette, aucun) → INTACT : la réconciliation ne touche que
        // les boutons de décision.
        nav.focus = Some(Stop::Rail(2));
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, Some(Stop::Rail(2)));
        nav.focus = Some(Stop::ChampPalette);
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, Some(Stop::ChampPalette));
        nav.focus = None;
        nav.relacher_focus_decision();
        assert_eq!(nav.focus, None);

        // La fin d'attente (même primitive) libère aussi le focus bouton — inchangé.
        nav.focus = Some(Stop::BoutonApprouver);
        nav.set_approbation_attendue(false);
        assert_eq!(nav.focus, None, "fin d'attente : focus bouton libéré (contrat existant)");
    }

    /// INV-2 — le vocabulaire des dots de la table ronde n'utilise les couleurs « preuve » QUE
    /// via l'état réel : FAINT statique sans preuve (non clôturée), vert pour terminée, accent
    /// pour vivante (la peinture échantillonne, jamais n'invente ici — les tuiles du dashboard
    /// passent par [`couleur_dot_session`]).
    #[test]
    fn dot_sessions_vocabulary_honnete() {
        assert_eq!(couleur_dot_session(StatutSession::NonCloturee), super::super::FAINT);
        assert_eq!(couleur_dot_session(StatutSession::Terminee), super::super::GREEN);
        assert_eq!(couleur_dot_session(StatutSession::Vivante), super::super::ACCENT);
    }

    /// Statut pur : live ⇔ la vivacité porte l'id du fichier (seul un événement moteur bascule) ;
    /// sinon lecture du ledger (`session_end` après start).
    #[test]
    fn statut_ligne_selon_vivacite_et_ledger() {
        let ligne = LigneSession {
            id: "20261221-211848-10f7".into(),
            nom: "Winston".into(),
            resume: bmad_core::ResumeSession {
                id: "20261221-211848-10f7".into(),
                agent: "a".into(),
                modele: "m".into(),
                date: String::new(),
                nb_messages: 0,
                tokens: 0,
                close: bmad_core::Cloture::NonCloturee,
            },
        };
        assert_eq!(statut_session(&ligne, &[]), StatutSession::NonCloturee);
        assert_eq!(
            statut_session(&ligne, &[SessionVivante { cle: "autre".into(), id: "autre-id".into() }]),
            StatutSession::NonCloturee,
            "une entrée dont l'id est celui d'UNE AUTRE ligne ne touche pas celle-ci (REQ-08)");
        assert_eq!(
            statut_session(&ligne, &[SessionVivante { cle: "principale".into(), id: ligne.id.clone() }]),
            StatutSession::Vivante,
            "chaque dot lit SA clé : l'id du fichier est la preuve");
    }

    /// Rescanner le ledger (INV-3) : une ligne par `.jsonl`, résumé pur, nom résolu du roster,
    /// tri du plus récent au plus ancien ; dossier absent = état vide, jamais de panic.
    #[test]
    fn rescanner_ledgers_sur_temp() {
        let racine = std::env::temp_dir().join(format!(
            "bmad-ui-rail-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let dossier = racine.join("_bmad-output").join("chat");
        std::fs::create_dir_all(&dossier).unwrap();
        std::fs::write(
            dossier.join("20261221-211848-10f7.jsonl"),
            concat!(
                r#"{"v":1,"ts":"2026-12-21T21:18:48+01:00","kind":"session_start","agent":"bmad-agent-architect","modele":"m"}"#, "\n",
                r#"{"v":1,"ts":"t","kind":"message","role":"user","contenu":"salut","tour":1}"#, "\n",
                r#"{"v":1,"ts":"t","kind":"turn_done","tokens_est":36,"ttft_ms":0,"budget":16384}"#, "\n",
            ),
        )
        .unwrap();
        std::fs::write(
            dossier.join("20261220-100000-0001.jsonl"),
            r#"{"v":1,"ts":"2026-12-20T10:00:00+01:00","kind":"session_start","agent":"inconnu","modele":"m"}"#,
        )
        .unwrap();
        std::fs::write(dossier.join("bruit.txt"), "pas un ledger").unwrap();

        let roster = vec![bmad_core::Membre {
            code: "bmad-agent-architect".into(),
            name: "Winston".into(),
            title: "System Architect".into(),
            skill: "bmad-agent-architect".into(),
            module: "bmod-method".into(),
            module_installe: true,
        }];
        let lignes = rescanner_ledgers(&racine, &roster);
        assert_eq!(lignes.len(), 2, ".txt ignoré");
        assert_eq!(lignes[0].id, "20261221-211848-10f7", "tri du plus récent au plus ancien");
        assert_eq!(lignes[0].nom, "Winston — System Architect");
        assert_eq!(lignes[0].resume.nb_messages, 1);
        assert_eq!(lignes[0].resume.tokens, 36);
        assert_eq!(lignes[1].nom, "inconnu", "repli honnête sur le code agent");

        // Dossier absent : état vide contractuel, jamais de panic.
        assert!(rescanner_ledgers(&racine.join("absent"), &roster).is_empty());
        let _ = std::fs::remove_dir_all(&racine);
    }

    /// D1 (géométrie du repli) — bornes exactes du glissement .3 s : avant → pose de départ,
    /// après la durée → cible ; entre les deux, strictement bornée.
    #[test]
    fn facteur_glissement_bornes_exactes() {
        let t0 = std::time::Instant::now();
        let t = TweenRail { debut: t0, de: 1.0, vers: 0.0 };
        assert_eq!(facteur_tween(&t, t0), 1.0);
        let tarde = t0 + std::time::Duration::from_secs(1);
        assert_eq!(facteur_tween(&t, tarde), 0.0);

        // Ctrl+B puis Ctrl+B en pleine route : repart de la pose courante sans à-coup.
        let mut nav = NavState::default();
        nav.basculer_rail(t0 + std::time::Duration::from_millis(1));
        assert!(nav.facteur_rail(t0) >= 0.9); // au très début du repli, quasi ouvert.
    }

    /// E05-REQ-01 EDGE_STACKED — Réglages + palette empilées : Esc ne referme QUE la palette ;
    /// Réglages reste ouvert dessous, un second Esc le referme (pile E03 réutilisée telle quelle).
    #[test]
    fn reglages_empile_sous_palette_esc_dessus_seule() {
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES);
        nav.ouvrir_palette();
        assert_eq!(nav.couches, vec![Couche::Reglages, Couche::Palette]);
        // Icône Réglages au clavier (Tab + Enter) palette au-dessus : instance unique — pas de
        // second Reglages empilé sous la palette.
        nav.ouvrir_couche(REGLAGES);
        assert_eq!(nav.couches, vec![Couche::Reglages, Couche::Palette]);
        nav.pop_couche(); // Esc 1 : la palette (dessus) seule.
        assert_eq!(nav.couches, vec![Couche::Reglages]);
        nav.pop_couche(); // Esc 2 : la fenêtre Réglages.
        assert!(nav.couches.is_empty());
    }

    /// E03-REQ-06 — Ctrl+K : ouvre la palette ; déjà au sommet → no-op anti-doublon (double
    /// frappe) ; le focus suit l'ouverture sur le champ (contrat « couche reçoit le focus »).
    #[test]
    fn ouvrir_palette_anti_doublon_et_focus() {
        let mut nav = NavState::default();
        nav.ouvrir_couche(SKILLS);
        nav.ouvrir_palette();
        assert_eq!(nav.couches.last(), Some(&Couche::Palette));
        nav.ouvrir_palette(); // anti-doublon : pas une deuxième palette empilée.
        assert_eq!(nav.couches.len(), 2);
        assert_eq!(nav.focus, Some(Stop::ChampPalette));

        nav.pop_couche();
        nav.pop_couche();
        assert_eq!(nav.focus, None, "le champ-focus est libéré à la fermeture de la palette");
    }
}

/// Tests de la pile de couches CONTRE le mécanisme egui réel (headless) : un vrai `egui::Context`
/// piloté par `Context::run` avec des événements synthétiques — ni fenêtre, ni affichage, mais la
/// même machine d'interaction (hit-test, backdrop, pop) que l'app pilote dans la vraie fenêtre.
#[cfg(test)]
mod tests_couches {
    use super::*;

    /// E14-REQ-04 — ages l'ouverture de TOUTES les couches jusqu'à la pose de repos (géométrie
    /// FINALE) : les tests qui cliquent sur le CONTENU d'un panneau (✕, boutons) pincent la
    /// géométrie peinte, pas le tween d'ouverture.
    fn ageder_pile(nav: &mut NavState) {
        for t in nav.ouvert_at.iter_mut() {
            *t -= std::time::Duration::from_secs(5);
        }
    }

    /// E14-REQ-04 STACKED — deux couches portent CHACUN son horodatage d'ouverture ; le pop
    /// du dessus amorce SON propre reverse 200 ms sans toucher la dessous (qui garde sa
    /// position de pile ET son horodatage).
    #[test]
    fn pile_deux_horodatages_fermeture_isolement() {
        let mut nav = NavState::default();
        nav.ouvrir_couche(SPRINT);
        nav.ouvrir_couche(DOCUMENTS);
        assert_eq!(nav.couches.len(), 2);
        assert_eq!(nav.ouvert_at.len(), 2, "chaque couche porte SON horodatage");
        nav.pop_couche(); // haut de pile (Documents).
        assert_eq!(nav.couches, vec![Couche::Attente(SPRINT)], "la pile réelle est déjà poppée");
        assert_eq!(nav.ouvert_at.len(), 1, "la dessous garde SON horodatage");
        assert_eq!(nav.fermetures.len(), 1, "le dessus amorce SON propre reverse");
        let f = nav.fermetures[0];
        assert_eq!(f.couche, Couche::Attente(DOCUMENTS));
        assert_eq!(f.profondeur, 1, "position de cascade au moment du pop");
    }

    /// E14-REQ-04 — Échap en pleine ouverture = continuité : le snapshot est la pose COURANTE
    /// (couche fraîche ≈ u = 0, scale ~0.6), pas la pose de repos (scale 1.0).
    #[test]
    fn pop_en_pleine_ouverture_snapshot_pose_courante() {
        let mut nav = NavState::default();
        nav.pousser(Couche::Chat); // couche fraîche : u ≈ 0.
        nav.pop_couche();
        let f = nav.fermetures[0];
        assert!(
            f.pose_depart.scale < 0.7,
            "snapshot = pose d'ouverture en cours (scale ~0.6), pas le repos (1.0)"
        );
    }

    /// E14-REQ-04 — la machine palette (après copie) pop SANS signature : SON tween de fade
    /// 150 ms propre reste le seul exit (mouvement hors signature conservé).
    #[test]
    fn pop_sans_signature_ne_cree_pas_de_fermeture() {
        let mut nav = NavState::default();
        nav.ouvrir_palette();
        nav.pop_couche_sans_signature();
        assert!(nav.couches.is_empty());
        assert!(nav.fermetures.is_empty(), "pas de reverse 200 ms par-dessus le fade palette");
        assert_eq!(nav.focus, None);
    }

    /// E14-REQ-04 — `remonter` (idiome Aperçu) : retire toute instance puis repousse au-dessus
    /// avec horodatage neuf ; le vecteur parallèle reste synchronisé (pas de décalage).
    #[test]
    fn remonter_repush_au_dessus_avec_horodatage_neuf() {
        let mut nav = NavState::default();
        nav.pousser(Couche::Chat);
        nav.pousser(Couche::Apercu);
        nav.remonter(Couche::Chat);
        assert_eq!(nav.couches, vec![Couche::Apercu, Couche::Chat]);
        assert_eq!(nav.ouvert_at.len(), 2, "vecteur parallèle intact");
    }

    /// E14 S2 (G5a) — clic sur le CONTENU immédiatement après un push (SANS `ageder_pile`) :
    /// la couche est interactive dès son premier frame, à sa position ANIMÉE
    /// (INTERACT_DURING_OPEN) — le ✕ calculé depuis la pose courante remonte `fermer`.
    /// Discipline : egui route un clic sur les rects du pass PRÉCÉDENT — la cible est donc
    /// recomptée APRÈS la frame de chauffe (le premier frame est lourd : atlas + galleys,
    /// la pose animée a bougé) ; deux frames de chauffe tiennent le résidu au µs.
    #[test]
    fn clic_contenu_immediat_apres_push_sans_ageder() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES); // push frais : u ≈ 0 — pose animée, pas de repos.
        let mut etat = super::super::reglages::EtatReglages::default();
        let mut ping = super::super::ping::EtatPing::default();
        let mut carte_gate = super::super::reglages::EtatCarteGate::default();
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let run = |ctx: &egui::Context,
                   nav: &mut NavState,
                   etat: &mut super::super::reglages::EtatReglages,
                   ping: &mut super::super::ping::EtatPing,
                   carte_gate: &mut super::super::reglages::EtatCarteGate,
                   docs: &super::super::documents_view::DocsDisque,
                   events: Vec<egui::Event>,
                   retours: &mut GestesPile| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        *retours = dessiner_couches(
                            ui,
                            screen,
                            nav,
                            None,
                            None,
                            docs,
                            0,
                            std::path::Path::new("."),
                            Some(etat),
                            Some(ping),
                            Some(carte_gate),
                            None,
                            None,
                            None,
                            None,
                            None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                        );
                    });
                },
            );
        };
        let mut ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, &mut ping, &mut carte_gate, &docs, vec![], &mut ret); // frame de chauffe lourde (atlas + galleys).
        run(&ctx, &mut nav, &mut etat, &mut ping, &mut carte_gate, &docs, vec![], &mut ret); // frame de chauffe légère : le pass tourne vite.
        // egui route le clic sur les rects du pass PRÉCÉDENT : la pose animée ayant bougé entre
        // T0 et la frame de chauffe (premier frame = atlas + galleys, des dizaines de ms), le ✕
        // cliquable est CELUI ÉCHANTILLONNÉ PAR LA FRAME DE CHAUFFE — recompté ici, µs après.
        let pose_chauffe = nav.pose_ouverture(0, std::time::Instant::now());
        assert!(pose_chauffe.scale < 0.999, "toujours en tween : le test ne fait PAS ageder la pile");
        // egui route le clic sur les rects du pass PRÉCÉDENT, dont la pose a été échantillonnée
        // au début de ce pass : la pose recomptée ici (µs après) peut avoir avancé d'un rien —
        // et le plan « dégradés conformes mockup » ajoute un premier pass de génération de
        // textures (cache [`crate::degrade`]) qui élargit cette fenêtre sous contention CPU.
        // Boucle de reprise : chaque tentative recompté la pose à l'instant courant et reclique
        // le ✕ ANIMÉ ; à partir de la 2e tentative le pass routé est une frame légère (cache
        // texture chaud) — la fenêtre de race revient au bruit de base du test.
        for _ in 0..5 {
            let pose = nav.pose_ouverture(0, std::time::Instant::now());
            let rect = super::super::rect_transforme(geom_couche(screen, 0, 1.0, Couche::Reglages), &pose);
            let xbtn = super::super::reglages::rect_fermer(rect, 1.0);
            run(&ctx, &mut nav, &mut etat, &mut ping, &mut carte_gate, &docs, vec![clic(xbtn.center(), true), clic(xbtn.center(), false)], &mut ret);
            if ret.fermer {
                break;
            }
        }
        assert!(ret.fermer, "clic contenu immédiat après push : geste à la position animée");
    }

    /// E14 S2 (G5b) — cycle de vie fermeture : pop → elapsed > 200 ms → `dessiner_couches`
    /// purge à l'entrée (`fermetures` vide) : le reverse ne survit jamais à ses 200 ms.
    #[test]
    fn fermeture_purgee_apres_200ms() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES);
        nav.pop_couche();
        assert_eq!(nav.fermetures.len(), 1, "le pop amorce le reverse");
        for f in nav.fermetures.iter_mut() {
            f.debut -= std::time::Duration::from_secs(1); // elapsed > 200 ms.
        }
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let _ = ctx.run(
            egui::RawInput { screen_rect: Some(screen), ..Default::default() },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    dessiner_couches(
                        ui,
                        screen,
                        &mut nav,
                        None,
                        None,
                        &docs,
                        0,
                        std::path::Path::new("."),
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None,
                        None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                    );
                });
            },
        );
        assert!(nav.fermetures.is_empty(), "reverse purgé après 200 ms");
    }

    /// E14 S2 (BH1/E2) — ids de fermeture : compteur unique, jamais en collision avec les
    /// profondeurs de couche (la pile est renumérotée après pop ; une `profondeur` figée au
    /// pop aurait pu collisionner avec l'ids d'une couche maintenant à cette profondeur).
    #[test]
    fn ids_de_fermeture_uniques_sans_collision() {
        let mut nav = NavState::default();
        nav.pousser(Couche::Chat);
        nav.pousser(Couche::Apercu);
        nav.pop_couche();
        nav.pop_couche();
        let ids: Vec<usize> = nav.fermetures.iter().map(|f| d_fermeture(f.uid)).collect();
        assert_eq!(ids.len(), 2, "deux fermetures en vol");
        assert_ne!(ids[0], ids[1], "deux fermetures : ids distincts");
        assert!(ids.iter().all(|&i| i > 1000), "espace d'ids réservé : jamais une profondeur");
    }

    /// E05-REQ-01 EDGE_BACKDROP — fenêtre Réglages ouverte :
    /// - clic DANS la carte → la couche reste (le garde-fou `outside` fonctionne) ;
    /// - clic HORS de la carte → la couche du dessus se referme (idiome backdrop partagé E01/E03).
    #[test]
    fn clic_hors_carte_referme_la_couche_reglages() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES);
        let mut etat = super::super::reglages::EtatReglages::default();
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };

        // Carte Réglages centrée dans 1280×800 → rect (300,130)–(980,670) à pixels_per_point 1.
        // 1) Clic dans la carte (zone bandeau, aucun widget à cette position) → la couche reste.
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![clic(pos2(350.0, 610.0), true), clic(pos2(350.0, 610.0), false)],
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut ping = super::super::ping::EtatPing::default();
                    dessiner_couches(
                        ui,
                        screen,
                        &mut nav,
                        None,
                        None,
                        &docs,
                        0,
                        std::path::Path::new("."),
                        Some(&mut etat),
                        Some(&mut ping),
                        None,
                        None,
                        None, // E10 — aperçu non câblé dans ce test de couche.
                        None, // E10-REQ-03 — palette non câblée dans ce test de couche.
                        None, // E14 — catalogue non câblé dans ce test de couche.
                        None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                    );
                });
            },
        );
        assert_eq!(nav.couches, vec![Couche::Reglages], "clic dans la carte : la couche reste");

        // 2) Clic hors de la carte (coin haut-gauche) → la couche du dessus se referme.
        let _ = ctx.run(
            egui::RawInput {
                screen_rect: Some(screen),
                events: vec![clic(pos2(24.0, 24.0), true), clic(pos2(24.0, 24.0), false)],
                ..Default::default()
            },
            |ctx| {
                egui::CentralPanel::default().show(ctx, |ui| {
                    let mut ping = super::super::ping::EtatPing::default();
                    dessiner_couches(
                        ui,
                        screen,
                        &mut nav,
                        None,
                        None,
                        &docs,
                        0,
                        std::path::Path::new("."),
                        Some(&mut etat),
                        Some(&mut ping),
                        None,
                        None,
                        None, // E10 — aperçu non câblé dans ce test de couche.
                        None, // E10-REQ-03 — palette non câblée dans ce test de couche.
                        None, // E14 — catalogue non câblé dans ce test de couche.
                        None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                    );
                });
            },
        );
        assert!(nav.couches.is_empty(), "clic hors de la carte → la couche du dessus se referme");
    }

    /// Backlog 16 (REQ-03) — le panneau projet ne se pop JAMAIS au backdrop : le scrim du comp
    /// absorbe les clics sans fermer (premier lancement = aucune sortie interne). Géométrie du
    /// gabarit `.modal` pincée en même temps (~640 px, centre à 46 % de la hauteur écran,
    /// clamp écran−80 / 90 vh).
    #[test]
    fn panneau_projet_ne_se_pop_jamais_au_backdrop() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));

        // Géométrie (pincée dans `geom_couche`) : centre (640, 368) = 46 % de 800 ; 640×403.
        let rect_pj = geom_couche(screen, 0, 1.0, Couche::PanneauProjet);
        assert!((rect_pj.center().x - 640.0).abs() < 0.01 && (rect_pj.center().y - 368.0).abs() < 0.01);
        assert_eq!(rect_pj.size(), egui::vec2(640.0, 403.0), "gabarit comp : 640×403 à p=1");
        // Écran petit : largeur clampée écran−80 (700−80 = 620 < 640), hauteur 90 vh non bloquée.
        let screen_petit = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(700.0, 600.0));
        let rect_petit = geom_couche(screen_petit, 0, 1.0, Couche::PanneauProjet);
        assert_eq!(rect_petit.size(), egui::vec2(620.0, 403.0), "clamp largeur écran−80");

        // Fixture disque factice (jamais le vrai $HOME — INV-3 propre, lecture bornée).
        let base = std::env::temp_dir().join(format!("bmad-rail-backdrop-{}", std::process::id()));
        std::fs::create_dir_all(base.join("dossier")).expect("fixture backdrop");
        let mut etat_pj = super::super::panneau_projet::EtatPanneauProjet {
            mode: super::super::panneau_projet::Mode::Bloquant,
            home: base.clone(),
            selection: None,
            deploies: std::collections::HashSet::new(),
            cache: std::collections::HashMap::new(),
            anims: std::collections::HashMap::new(),
            creation: None,
            confirmation: None,
            installation: super::super::panneau_projet::EtatInstallation::default(),
            erreur: None,
            focus: super::super::panneau_projet::ZoneFocus::default(),
            scroll: 0.0,
            gestes: super::super::panneau_projet::GestesPanneauProjet::default(),
        };
        let mut nav = NavState::default();
        nav.pousser(Couche::PanneauProjet);
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let mut paint = |events: Vec<egui::Event>| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        dessiner_couches(
                            ui,
                            screen,
                            &mut nav,
                            None,
                            None,
                            &docs,
                            0,
                            std::path::Path::new("."),
                            None,
                            None,
                            None,
                            None,
                            None, // E10 — aperçu non câblé dans ce test de couche.
                            None, // E10-REQ-03 — palette non câblée dans ce test de couche.
                            None, // E14 — catalogue non câblé dans ce test de couche.
                            Some(&mut etat_pj), // Backlog 16 — panneau projet câblé.
                        );
                    });
                },
            );
        };
        // Chauffe (rects du pass précédent) puis clic hors carte (coin haut-gauche) : le scrim
        // absorbe — la pile est INTACTE (REQ-03 : aucune sortie interne au premier lancement).
        paint(vec![]);
        paint(vec![clic(pos2(24.0, 24.0), true), clic(pos2(24.0, 24.0), false)]);
        assert_eq!(nav.couches, vec![Couche::PanneauProjet], "clic backdrop : jamais de pop (REQ-03)");
        std::fs::remove_dir_all(&base).ok();
    }

    /// E05-REQ-08 CLOSE_X — le ✕ de l'en-tête du comp remonte `fermer` (le shell pop la pile,
    /// même effet qu'Esc) ; un clic ailleurs dans l'en-tête ne ferme pas.
    #[test]
    fn clic_x_referme_la_couche_reglages() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES);
        ageder_pile(&mut nav); // E14-REQ-04 — pose de repos : le ✕ est pinné à la géométrie FINALE.
        let mut etat = super::super::reglages::EtatReglages::default();
        // E07-REQ-06 — la branche Réglages exige les TROIS états (champs + ping + carte gate).
        let mut carte_gate = super::super::reglages::EtatCarteGate::default();
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        // Géométrie OQ1 : min(1560,98vw)=1254.4 × min(840,90vh)=720, centrée dans 1280×800.
        let carte = egui::Rect::from_center_size(screen.center(), egui::vec2(1254.4, 720.0));
        let xbtn = super::super::reglages::rect_fermer(carte, 1.0);
        // `Context::run` renvoie FullOutput : les gestes sont capturés par la closure. Les clics
        // sont routés avec les rects du pass PRÉCÉDENT (egui 0.31 « widget interaction happens at
        // the start of the pass ») — une frame de chauffe sans événement précède chaque clic.
        let run = |ctx: &egui::Context,
                  nav: &mut NavState,
                  etat: &mut super::super::reglages::EtatReglages,
                  carte_gate: &mut super::super::reglages::EtatCarteGate,
                  docs: &super::super::documents_view::DocsDisque,
                  events: Vec<egui::Event>,
                  retours: &mut GestesPile| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let mut ping = super::super::ping::EtatPing::default();
                        *retours = dessiner_couches(
                            ui,
                            screen,
                            nav,
                            None,
                            None,
                            docs,
                            0,
                            std::path::Path::new("."),
                            Some(etat),
                            Some(&mut ping),
                            Some(carte_gate),
                            None,
                            None, // E10 — aperçu non câblé dans ce test de couche.
                            None, // E10-REQ-03 — palette non câblée dans ce test de couche.
                            None, // E14 — catalogue non câblé dans ce test de couche.
                            None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                        );
                    });
                },
            );
        };

        // 0) Frame de chauffe : pose les rects du pass précédent pour le routage des clics.
        let mut ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, &mut carte_gate, &docs, vec![], &mut ret);

        // 1) Clic sur le ✕ → fermer remonté ; le shell (même pop qu'Esc) referme la couche.
        run(
            &ctx,
            &mut nav,
            &mut etat,
            &mut carte_gate,
            &docs,
            vec![clic(xbtn.center(), true), clic(xbtn.center(), false)],
            &mut ret,
        );
        assert!(ret.fermer, "clic ✕ → signal fermer");
        assert!(!ret.clic_ping, "clic ✕ → pas de clic ping");
        nav.pop_couche(); // le shell consomme fermer ainsi (dispatch main.rs).
        assert!(nav.couches.is_empty(), "✕ : la couche se referme comme au clavier");

        // 2) Clic ailleurs dans l'en-tête (zone titre) → pas de fermeture.
        nav.ouvrir_couche(REGLAGES);
        ageder_pile(&mut nav); // E14-REQ-04 — pose de repos (même discipline que le cas 1).
        run(&ctx, &mut nav, &mut etat, &mut carte_gate, &docs, vec![], &mut ret); // chauffe (pile re-ouverte).
        ret = GestesPile::default();
        run(
            &ctx,
            &mut nav,
            &mut etat,
            &mut carte_gate,
            &docs,
            vec![clic(pos2(carte.left() + 60.0, carte.top() + 20.0), true), clic(pos2(carte.left() + 60.0, carte.top() + 20.0), false)],
            &mut ret,
        );
        assert!(!ret.fermer, "clic hors ✕ : la couche reste");
        assert_eq!(nav.couches, vec![Couche::Reglages]);
    }

    /// E07-REQ-04 — le bouton « Évaluer le modèle » de la carte gate remonte `clic_evaluer`
    /// (le shell dispatchera `gate::lancer_evaluation`) ; EnCours et avec `modele` vide le
    /// bouton est DÉSACTIVÉ : le clic ne remonte RIEN (jamais d'évaluation aveugle — même
    /// principe que l'exit 2 du binaire). Même idiome que `clic_x_referme_la_couche_reglages` :
    /// frame de chauffe (le rect peint est miroir dans `EtatCarteGate.rect_bouton`) +
    /// `Event::PointerButton`.
    #[test]
    fn clic_bouton_evaluer_remonte_le_geste() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let run = |ctx: &egui::Context,
                  nav: &mut NavState,
                  etat: &mut super::super::reglages::EtatReglages,
                  carte: &mut super::super::reglages::EtatCarteGate,
                  events: Vec<egui::Event>,
                  retours: &mut GestesPile| {
            let _ = ctx.run(
                egui::RawInput {
                    screen_rect: Some(screen),
                    events,
                    ..Default::default()
                },
                |ctx| {
                    egui::CentralPanel::default().show(ctx, |ui| {
                        let mut ping = super::super::ping::EtatPing::default();
                        *retours = dessiner_couches(
                            ui,
                            screen,
                            nav,
                            None,
                            None,
                            &docs,
                            0,
                            std::path::Path::new("."),
                            Some(etat),
                            Some(&mut ping),
                            Some(carte),
                            None,
                            None, // E10 — aperçu non câblé dans ce test de couche.
                            None, // E10-REQ-03 — palette non câblée dans ce test de couche.
                            None, // E14 — catalogue non câblé dans ce test de couche.
                            None, // Backlog 16 — panneau projet non câblé dans ce test de couche.
                        );
                    });
                },
            );
        };

        // 1) Modele résolu : frame de chauffe (peint le bouton, miroir du rect), puis clic → geste.
        let mut nav = NavState::default();
        nav.ouvrir_couche(REGLAGES);
        ageder_pile(&mut nav); // E14-REQ-04 — pose de repos : la géométrie pinnée est la FINALE.
        let mut etat = super::super::reglages::EtatReglages::default();
        etat.modele = "qwen4-test".to_owned();
        let mut carte = super::super::reglages::EtatCarteGate::default();
        let mut ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, &mut carte, vec![], &mut ret);
        let bouton = carte.rect_bouton.expect("bouton peint à la frame de chauffe");
        run(&ctx, &mut nav, &mut etat, &mut carte, vec![clic(bouton.center(), true), clic(bouton.center(), false)], &mut ret);
        assert!(ret.clic_evaluer, "clic sur « Évaluer le modèle » → signal du geste");
        assert!(!ret.clic_ping, "le geste gate ne touche pas au ping");
        assert!(!ret.fermer, "le geste gate ne ferme pas la couche");

        // 2) Évaluation EnCours : garde du bouton désactivé — le clic ne remonte RIEN (INV-1 :
        //    zéro appel supplémentaire ; la garde du dispatch main.rs se double ici).
        carte.en_cours = true;
        run(&ctx, &mut nav, &mut etat, &mut carte, vec![], &mut ret); // chauffe (bouton re-peint désactivé).
        let bouton = carte.rect_bouton.expect("bouton re-peint EnCours");
        ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, &mut carte, vec![clic(bouton.center(), true), clic(bouton.center(), false)], &mut ret);
        assert!(!ret.clic_evaluer, "second clic EnCours : ignoré (bouton désactivé)");

        // 3) `modele` vide : bouton désactivé — jamais d'évaluation aveugle.
        let mut nav2 = NavState::default();
        nav2.ouvrir_couche(REGLAGES);
        ageder_pile(&mut nav2); // E14-REQ-04 — même discipline que le cas 1.
        let mut etat2 = super::super::reglages::EtatReglages::default(); // modele vide (défaut).
        let mut carte2 = super::super::reglages::EtatCarteGate::default();
        run(&ctx, &mut nav2, &mut etat2, &mut carte2, vec![], &mut ret);
        let bouton2 = carte2.rect_bouton.expect("bouton peint (modele vide)");
        ret = GestesPile::default();
        run(&ctx, &mut nav2, &mut etat2, &mut carte2, vec![clic(bouton2.center(), true), clic(bouton2.center(), false)], &mut ret);
        assert!(!ret.clic_evaluer, "modele vide : le clic ne part jamais (bouton désactivé)");
    }

}

// --- E8 → E09 : décisions pures extraites pour tests — CÂBLÉES dans le pont ------------------------------
//
// Deux critères tracés en dépendent (E8, généralisés E09-REQ-07..10) : (1) routage
// événement→vivantes à N clés, (2) prédicat rescan par clé d'événement. Ce ne sont PAS des copies
// décoratives : la boucle d'événements de `main.rs` passe PAR ces fonctions (via `pont`) — la suite
// garde la décision réelle, pas un doublon (c'est tout l'enjeu du finding : « supprimer/inverser
// un bras et le dot ment avec la suite verte » doit devenir impossible — AD-19).
// (Le critère (3) « dispatch clic ligne » a disparu avec le panneau Sessions — story « Rail nu,
// invitation chez soi ».)

/// Mise à jour de la vivacité À N (E8 critère (1) généralisé — E09-REQ-07/08, contrat dot INV-2) :
/// `SessionCreee` TOUTE CLÉ installe (ou remplace, clée `cle`) l'entrée de ce handle ; une
/// snapshot `Vivacite` retire TOUTE entrée dont la clé n'est plus portée. Retour : `true` si au
/// moins UNE entrée a été retirée (« relâchement d'une clé » → rescan imposé, E5/Q1a par clé).
/// Une snapshot portant une clé CONSERVE son entrée et ne réinstalle JAMAIS un handle retiré —
/// seule une preuve (`SessionCreee`) ajoute ; jamais de décrément optimiste (INV-2).
pub fn maj_vivantes(vivantes: &mut Vec<SessionVivante>, event: &bmad_engine::EngineEvent) -> bool {
    match event {
        bmad_engine::EngineEvent::SessionCreee { session, id, .. } => {
            match vivantes.iter_mut().find(|v| v.cle == *session) {
                Some(v) => v.id = id.clone(), // reprise : même clé, NOUVEL id de ledger.
                None => vivantes.push(SessionVivante { cle: session.clone(), id: id.clone() }),
            }
            false
        }
        bmad_engine::EngineEvent::Vivacite { sessions } => {
            let avant = vivantes.len();
            vivantes.retain(|v| sessions.iter().any(|k| k == &v.cle));
            vivantes.len() != avant
        }
        _ => false,
    }
}

/// Prédicat rescan (E8 critère (2) généralisé — E06-REQ-04 / E09-REQ-10, AI-6) : `true` si
/// l'événement oblige à relire le ledger du panneau Sessions. Sources : `TourFini` (totaux
/// corrigés par l'`usage` serveur), `SessionCreee` TOUTE CLÉ (fichier né → ligne à ajouter),
/// `TourAnnule`/`TourErreur` (AI-6 fondu E08 S2 — annulation et erreur écrivent aussi au ledger
/// `turn_abort`/`turn_error` + partiel) : les comptes du panneau ne restent jamais périmés,
/// quelle que soit la clé. Gardé par `predicat_rescan_annulation_et_erreur` et, au call site
/// réel du pont, par `pompage_tour_annule_ou_erreur_leve_rescan` (AGG-7).
pub fn predicat_rescan(event: &bmad_engine::EngineEvent) -> bool {
    match event {
        bmad_engine::EngineEvent::TourFini { .. } => true,
        bmad_engine::EngineEvent::SessionCreee { .. } => true,
        bmad_engine::EngineEvent::TourAnnule { .. } => true,
        bmad_engine::EngineEvent::TourErreur { .. } => true,
        _ => false,
    }
}

#[cfg(test)]
mod tests_glue_pures {
    use super::*;

    /// `maj_vivantes` (E8 critère (1) généralisé — E09-REQ-07/08) : DEUX clés vivantes suivies
    /// côte à côte (plus de clé pilote dans l'état) ; une snapshot `Vivacite` qui ne porte plus
    /// une clé retire SON entrée et retourne le retrait (rescan imposé, E5/Q1a par clé) ; une
    /// snapshot portant une clé la CONSERVE ; un handle retiré n'est JAMAIS réinstallé par une
    /// snapshot — seule la preuve `SessionCreee` ajoute (INV-2, jamais de décrément optimiste).
    #[test]
    fn maj_vivantes_deux_cles_a_la_prouve() {
        let cle_a = "principale";
        let cle_b = "20261223-090000-b0b0"; // ligne reprise : SA clé = l'id de son ledger.
        let mut vivantes: Vec<SessionVivante> = Vec::new();
        // E09-REQ-07 : deux SessionCreee (deux clés) → les DEUX lignes suivies, aucune clé pilote.
        assert!(!maj_vivantes(
            &mut vivantes,
            &bmad_engine::EngineEvent::SessionCreee {
                session: cle_a.to_owned(),
                id: "20261221-100000-10f7".to_owned(),
                agent: "winston".to_owned(),
            }
        ));
        assert!(!maj_vivantes(
            &mut vivantes,
            &bmad_engine::EngineEvent::SessionCreee {
                session: cle_b.to_owned(),
                id: cle_b.to_owned(),
                agent: "winston".to_owned(),
            }
        ));
        assert_eq!(
            vivantes,
            vec![
                SessionVivante { cle: cle_a.to_owned(), id: "20261221-100000-10f7".to_owned() },
                SessionVivante { cle: cle_b.to_owned(), id: cle_b.to_owned() },
            ],
            "les deux clés vivantes, ordre d'arrivée préservé"
        );
        // E09-REQ-08 / INV-2 — `TourAnnule` SEUL ne retire RIEN : les handles survivent aux
        // tours (moteur gelé AD-5 ; interprétation REV-10 du plan) — seul `Vivacite` retire.
        // Un futur bras « TourAnnule ⇒ retire » installerait le décrément optimiste interdit
        // (AD-19 : cette assertion le rend rouge).
        let annule_seul =
            bmad_engine::EngineEvent::TourAnnule { session: cle_a.to_owned(), partiel: String::new() };
        assert!(!maj_vivantes(&mut vivantes, &annule_seul), "TourAnnule seul : aucun retrait");
        assert_eq!(vivantes.len(), 2, "les handles survivent au tour — zéro décrément optimiste");
        // E09-REQ-08/09 : une snapshot ne portant QUE la clé B → A s'éteint SUR PREUVE (retrait
        // retourné), B reste allumé ; badge = 1.
        let event = bmad_engine::EngineEvent::Vivacite { sessions: vec![cle_b.to_owned()] };
        assert!(maj_vivantes(&mut vivantes, &event), "retrait de A → rescan imposé (E5/Q1a par clé)");
        assert_eq!(vivantes, vec![SessionVivante { cle: cle_b.to_owned(), id: cle_b.to_owned() }]);
        // Snapshot portant encore B → conservée, PAS de retrait.
        let event = bmad_engine::EngineEvent::Vivacite { sessions: vec![cle_b.to_owned()] };
        assert!(!maj_vivantes(&mut vivantes, &event));
        // Le relâchement FINAL de B : retrait ; une snapshot vide ne réinstalle JAMAIS un handle.
        let event = bmad_engine::EngineEvent::Vivacite { sessions: vec!["aucune".to_owned()] };
        assert!(maj_vivantes(&mut vivantes, &event));
        let event = bmad_engine::EngineEvent::Vivacite { sessions: vec![] };
        assert!(!maj_vivantes(&mut vivantes, &event), "une snapshot ne réinstalle jamais");
        assert!(vivantes.is_empty());
        // Reprise : même clé, NOUVEL id de ledger — l'entrée est remplacée clée `cle`.
        maj_vivantes(
            &mut vivantes,
            &bmad_engine::EngineEvent::SessionCreee { session: cle_b.to_owned(), id: "nouvel-id".to_owned(), agent: "a".to_owned() },
        );
        assert_eq!(vivantes.len(), 1);
        assert_eq!(vivantes[0].id, "nouvel-id", "la reprise remplace l'id clée `cle`");
        // Autres événements → aucun effet sur la vivacité.
        let event = bmad_engine::EngineEvent::TourFini {
            session: "x".to_owned(),
            tour: 1,
            usage: None,
            tokens_est: 0,
            ttft_ms: 0,
            tok_s: None,
        };
        assert!(!maj_vivantes(&mut vivantes, &event));
    }

    /// E09-REQ-08 : une session détient un handle ouverte → SEUL son dot s'allume ; l'autre
    /// ligne garde le vocabulaire de SON ledger — chaque dot ne lit que sa preuve.
    #[test]
    fn dot_de_chaque_ligne_lit_sa_propre_cle() {
        let ligne = |id: &str, close: bmad_core::Cloture| LigneSession {
            id: id.to_owned(),
            nom: "Winston".into(),
            resume: bmad_core::ResumeSession {
                id: id.to_owned(),
                agent: "a".into(),
                modele: "m".into(),
                date: String::new(),
                nb_messages: 0,
                tokens: 0,
                close,
            },
        };
        let a = ligne("id-a", bmad_core::Cloture::Terminee);
        let b = ligne("id-b", bmad_core::Cloture::NonCloturee);
        // Vivantes = [{cle_a, id-a}] : seul le dot de A s'allume ; B garde vert/FAINT selon ledger.
        let vivantes = vec![SessionVivante { cle: "cle-a".into(), id: "id-a".into() }];
        assert_eq!(statut_session(&a, &vivantes), StatutSession::Vivante);
        assert_eq!(statut_session(&b, &vivantes), StatutSession::NonCloturee, "B garde SON ledger");
    }

    /// Prédicat rescan par clé d'événement (E8 critère (2) → E09-REQ-10) : `TourFini`
    /// (totaux corrigés) et `SessionCreee` TOUTE CLÉ (fichier né) déclenchent le rescan ; tout
    /// le reste non — plus de clé pilote dans le prédicat.
    #[test]
    fn predicat_rescan_tour_fini_et_session_creee_toute_cle() {
        // TourFini → rescan nécessaire (totaux corrigés par l'usage serveur).
        let event = bmad_engine::EngineEvent::TourFini {
            session: "x".to_owned(),
            tour: 1,
            usage: None,
            tokens_est: 10,
            ttft_ms: 0,
            tok_s: None,
        };
        assert!(predicat_rescan(&event));
        // SessionCreee TOUTE CLÉ → fichier né → rescan (ligne à ajouter au panneau).
        for cle in ["principale", "20261223-090000-b0b0", "une-troisieme"] {
            let event = bmad_engine::EngineEvent::SessionCreee {
                session: cle.to_owned(),
                id: "id".to_owned(),
                agent: "a".to_owned(),
            };
            assert!(predicat_rescan(&event), "SessionCreee toute clé → rescan ({cle})");
        }
        // Vivacite seule → pas de rescan (le retrait impose le sien, gardé par `maj_vivantes`).
        let event = bmad_engine::EngineEvent::Vivacite { sessions: vec!["principale".to_owned()] };
        assert!(!predicat_rescan(&event));
    }

    /// AI-6 fondu (E08-REQ-26) généralisé par clé d'événement (E09-REQ-10) : `TourAnnule` et
    /// `TourErreur` exigent le rescan QUELQUE SOIT la clé — les comptes du panneau ne restent
    /// jamais périmés après annulation ou erreur (le partiel et la ligne d'erreur écrits au
    /// ledger sont relus). Les bras E06 existants sont inchangés.
    #[test]
    fn predicat_rescan_annulation_et_erreur() {
        let annule = bmad_engine::EngineEvent::TourAnnule { session: "x".to_owned(), partiel: String::new() };
        assert!(predicat_rescan(&annule), "l'annulation écrit au ledger (turn_abort)");
        let erreur = bmad_engine::EngineEvent::TourErreur {
            session: "x".to_owned(),
            tour: 2,
            cause: bmad_engine::CauseEchec::Timeout,
        };
        assert!(predicat_rescan(&erreur), "l'erreur écrit au ledger (turn_error)");
        // Bras E06 inchangés : TourFini (totaux corrigés par l'usage serveur).
        let fini = bmad_engine::EngineEvent::TourFini {
            session: "x".to_owned(),
            tour: 1,
            usage: None,
            tokens_est: 0,
            ttft_ms: 0,
            tok_s: None,
        };
        assert!(predicat_rescan(&fini));
        // Tout le reste non : le prédicat ne devient pas un rescan par frame.
        let delta = bmad_engine::EngineEvent::Delta { session: "x".to_owned(), texte: "t".to_owned() };
        assert!(!predicat_rescan(&delta));
    }

    /// E08-REQ-26 — comptes FRAIS : le rescan relit le disque (INV-3) ; un ledger porteur d'un
    /// message partiel produit une ligne honnête — les comptes affichés comptent les partiels et
    /// la ligne reste NonCloturee sans `session_end`. GARDE EXACTE de ce test (revue quick S2,
    /// finding 4) : les kinds `turn_abort`/`turn_error` du fixture sont des traces que
    /// `resume_session` ignore par design (AD-4) — leur fraîcheur après annulation/erreur passe
    /// par le déclencheur de rescan, gardé par `predicat_rescan_annulation_et_erreur` et
    /// `pompage_tour_annule_ou_erreur_leve_rescan`. Fixture réaliste (un vrai ledger
    /// post-annulation+erreur), assemblé avec le sérialiseur du core (`Ligne::nouvelle` +
    /// `ecrire_ligne`) — aucun JSON écrit à la main. Dossier temporaire unique, nettoyé en
    /// sortie (pas de dépendance `tempfile`).
    #[test]
    fn rescanner_ledgers_comptes_frais_partiel_et_erreur() {
        use bmad_core::ledger::{ecrire_ligne, ContenuLedger, Details, Ligne};
        let base = std::env::temp_dir().join(format!(
            "bmad-ui-rescan-{}-{}",
            std::process::id(),
            std::time::SystemTime::now().duration_since(std::time::UNIX_EPOCH).unwrap().as_nanos()
        ));
        let dossier = base.join("_bmad-output").join("chat");
        std::fs::create_dir_all(&dossier).unwrap();
        let id = "20261222-210000-ab12";
        let lignes = [
            Ligne::nouvelle("2026-12-22T21:00:00", Details::SessionStart { agent: "winston".to_owned(), modele: "m".to_owned() }),
            Ligne::nouvelle("2026-12-22T21:00:01", Details::Message { role: "user".to_owned(), contenu: ContenuLedger::Texte("un".to_owned()), tour: 1, tentative: None, partiel: None, interrompu: None }),
            Ligne::nouvelle("2026-12-22T21:00:02", Details::Message { role: "assistant".to_owned(), contenu: ContenuLedger::Texte("deux".to_owned()), tour: 1, tentative: Some(1), partiel: Some(true), interrompu: Some("user".to_owned()) }),
            Ligne::nouvelle("2026-12-22T21:00:03", Details::TurnAbort { texte_recu: 4 }),
            Ligne::nouvelle("2026-12-22T21:00:04", Details::Message { role: "user".to_owned(), contenu: ContenuLedger::Texte("trois".to_owned()), tour: 2, tentative: None, partiel: None, interrompu: None }),
            Ligne::nouvelle("2026-12-22T21:00:05", Details::TurnError { cause: "timeout".to_owned(), texte_recu: 0 }),
        ];
        let brut: String = lignes.iter().map(ecrire_ligne).collect();
        std::fs::write(dossier.join(format!("{id}.jsonl")), brut).unwrap();

        let roster = bmad_core::scanner_roster(&base.join(".agents").join("skills")).membres;
        let lignes_panneau = rescanner_ledgers(&base, &roster);
        std::fs::remove_dir_all(&base).ok();

        assert_eq!(lignes_panneau.len(), 1, "une ligne par fichier ledger");
        let ligne = &lignes_panneau[0];
        assert_eq!(ligne.id, id);
        assert_eq!(ligne.resume.agent, "winston");
        // Comptes frais : les messages PARTIELS sont comptés (le ledger est la vérité) ; les
        // kinds turn_abort/turn_error du fixture sont des traces ignorées par resume_session
        // (AD-4) — leur fraîcheur passe par le déclencheur de rescan, gardé ailleurs.
        assert_eq!(ligne.resume.nb_messages, 3, "partials compris");
        assert_eq!(ligne.resume.close, bmad_core::Cloture::NonCloturee, "pas de session_end ici");
    }
}

/// E10-REQ-01 — couche dédiée `Couche::Aperçu` : géométrie panneau partagé 680×540
/// (`PANNEAU_W/H`, même gabarit que Sprint/Documents) + pile : `Esc` referme d'abord
/// l'aperçu (le chat dessous garde son fil intact).
#[cfg(test)]
mod tests_e10_apercu {
    use super::*;

    #[test]
    fn couche_apercu_geometrie_panneau_et_pile_esc() {
        let screen = Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let r = geom_couche(screen, 0, 1.0, Couche::Apercu);
        assert_eq!(
            r.size(),
            egui::vec2(super::super::tickets_view::PANNEAU_W, super::super::tickets_view::PANNEAU_H),
            "géométrie panneau partagé 680×540"
        );

        let mut nav = NavState::default();
        nav.couches.push(Couche::Chat);
        nav.couches.push(Couche::Apercu);
        nav.pop_couche(); // Esc : l'aperçu (dessus) se referme en premier.
        assert_eq!(nav.couches, vec![Couche::Chat], "le chat dessous garde son fil");
        nav.pop_couche();
        assert!(nav.couches.is_empty(), "pile vide = no-op silencieux");
    }
}
