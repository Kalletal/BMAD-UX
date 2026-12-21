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
const FOCUS_RING_W: f32 = 2.0; // EXPERIENCE.md « focus ring accent discret 2 px »

/// `--softacc` : fond actif des items rail (comp `.ritem.on`) — dérivé EXCLUSIVEMENT de --accent,
/// même dérivation que la sélection texte de `transplanted_visuals`.
fn softacc() -> Color32 {
    let a = super::ACCENT;
    Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (0.13_f32 * 255.0).round() as u8)
}

/// Pastille active : comp `.ritem.on::after` pilule 14×3 gradient deep→glow — aplatie au milieu
/// de la famille comme le core du logo mark (egui n'a pas de gradient direct ; approximation
/// actée, même arbitrage que `draw_logo_mark`).
const PASTILLE_GRAD_MILIEU: Color32 = Color32::from_rgb(0x46, 0xaf, 0xec);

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
pub const SESSIONS: usize = 4;
pub const DOCUMENTS: usize = 5;
pub const REGLAGES: usize = 6;

/// Ordre exact du comp rail ; Réglages en DERNIER (ancré en bas — `rspacer` flex).
fn items() -> &'static [RailItemDef] {
    &[
        RailItemDef {
            astuce: "Table ronde — cockpit permanent, intact sous les couches",
            attente: None, // Table ronde = la vue permanente ; jamais remplacée (matrice gelée).
        },
        RailItemDef {
            astuce: "Skills & Workflows · Ctrl K pour la palette — écran à venir",
            attente: Some(VueAttente {
                titre: "Skills & Workflows",
                corps: "Écran à venir — cette couche se posera au-dessus du cockpit permanent.",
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
            // HONNÊTETÉ INV-2 : pas de « 2 en cours » inventé — le dot Sessions reste « — ».
            astuce: "Sessions · hors ligne — pas de moteur pour l'instant",
            attente: Some(VueAttente {
                titre: "Sessions",
                corps: "Pas de moteur : aucun état affiché, aucun inventé.",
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

pub const NB_ITEMS: usize = 7;

// --- État de navigation (pile Esc + focus + rail repliable) ---------------------------------------

/// Une couche de la pile overlay — dessinée AU-DESSUS du cockpit permanent sans jamais le
/// remplacer ; le haut de pile (`last()`) se referme en premier à Échap.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Couche {
    /// Panneau placeholder D2 — index dans [`items`].
    Attente(usize),
    /// Palette Ctrl+K : placeholder honnête de navigation (recherche réelle = phase ultérieure).
    Palette,
    /// E05-REQ-01 — fenêtre flottante Réglages (config inférence figée + bandeau SearXNG inerte) :
    /// se pose AU-DESSUS du cockpit, jamais à sa place ; Esc la referme comme toute la pile.
    Reglages,
    /// E06-REQ-01 — panneau chat natif (epic chat streaming fenêtre) : se pousse AU-DESSUS de
    /// Sessions (cascade native +30,+26 par profondeur) ; Esc referme le chat d'abord et rend
    /// Sessions avec la session dedans. Géométrie dédiée 720×min(600,84vh) clamp 94vw.
    Chat,
}

/// Élément-focus de la navigation clavier — le focus ring 2 px accent l'entoure.
#[derive(Clone, Copy, PartialEq, Debug)]
pub enum Stop {
    Rail(usize),
    ChampPalette,
}

#[derive(Clone, Copy)]
struct TweenRail {
    debut: std::time::Instant,
    de: f32,
    vers: f32,
}

/// Glissement comp `.app{transition:... .3s cubic-bezier(.4,0,.2,1)}` — décision D1.
const RAIL_SLIDE_S: f32 = 0.3;

/// État complet du chrome de navigation — la sémantique vit ici (testée), pas dans le rendu.
#[derive(Default)]
pub struct NavState {
    /// Icône sous la pastille active ; suit la sélection (clic/Enter).
    pub selection: usize,
    /// Pile Esc — `last()` = couche du dessus. Vide = cockpit nu.
    pub couches: Vec<Couche>,
    /// Focus clavier courant (None = aucune navigation clavier encore entamée).
    pub focus: Option<Stop>,
    /// Rail replié ? (Ctrl+B — décision D1 : idiome comp « hidden-side ».) Cible du tween.
    rail_cachee: bool,
    tween: Option<TweenRail>,
    /// Machine à états du tooltip rail — réutilise l'idiome P1 (délai ~150 ms, jamais OS).
    astuce_rail: super::TipState,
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
                self.couches.push(Couche::Reglages);
            }
        } else if items().get(i).and_then(|d| d.attente).is_some() {
            self.couches.push(Couche::Attente(i));
        }
        self.selection = i;
    }

    /// Ctrl+K — ouvre la couche palette ; déjà au sommet ? no-op silencieux (anti-doublon sur
    /// double frappe). La couche reçoit le focus à l'ouverture (contrat du plan).
    pub fn ouvrir_palette(&mut self) {
        if self.couches.last() != Some(&Couche::Palette) {
            self.couches.push(Couche::Palette);
        }
        self.focus = Some(Stop::ChampPalette);
    }

    /// Esc — referme UNIQUEMENT la couche du dessus ; pile vide = no-op (aucun effet sur le
    /// catalogue). Si la palette ferme, son champ-focus n'existe plus → focus libéré.
    pub fn pop_couche(&mut self) {
        self.couches.pop();
        if self.focus == Some(Stop::ChampPalette) && !self.couches.contains(&Couche::Palette) {
            self.focus = None;
        }
    }

    /// Ordre des éléments-focus pour Tab/cycles : icônes rail (si le rail est visible — cible,
    /// pas l'animation), puis le champ de la palette ouverte. Les placeholders texte n'apportent
    /// AUCUN stop : aucune action clavier attachée (Design Notes du plan).
    pub fn ordre_stops(&self) -> Vec<Stop> {
        let mut stops = Vec::new();
        if !self.rail_cachee {
            for i in 0..NB_ITEMS {
                stops.push(Stop::Rail(i));
            }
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

/// Couleur du dot Sessions — HONNÊTE par construction : statique et neutre tant que le moteur des
/// sessions n'existe pas (INV-2). Jamais les couleurs « preuve » (vert disponible / accent live) :
/// aucun dot « en cours » sans état réel à prouver. Fonction pure, testée.
pub fn couleur_dot_sessions() -> Color32 {
    super::FAINT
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
        // Sessions : cadran + aiguilles. Le dot d'angle honnête est peint par `dessiner_rail`.
        SESSIONS => {
            painter.circle_stroke(pt(c, 8.0, 8.0, s), 5.5 * s, stroke);
            polyline(painter, &[pt(c, 8.0, 5.0, s), pt(c, 8.0, 8.2, s)], stroke);
            polyline(painter, &[pt(c, 8.0, 8.2, s), pt(c, 10.2, 9.6, s)], stroke);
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

        // Dot Sessions honnête (INV-2) : statique FAINT en coin haut-droit (comp `.rdot`) —
        // AUCUN glow ni pulse sans moteur à prouver ; `couleur_dot_sessions` testé.
        if i == SESSIONS {
            painter.circle_filled(
                pos2(rect.max.x - 11.5 * p, rect.top() + 11.5 * p),
                3.5 * p,
                couleur_dot_sessions(),
            );
        }

        // Pastille active (comp `.ritem.on::after`) : pilule 14×3 sous l'icône courante — elle
        // suit `nav.selection`, donc clic ET Enter ; jamais la vue dessous n'est remplacée.
        if actif {
            let w = 14.0 * p;
            let h = 3.0 * p;
            let pill = Rect::from_min_size(
                pos2(rect.center().x - w / 2.0, rect.bottom() + RAIL_GAP * p * 0.5),
                egui::vec2(w, h),
            );
            painter.rect_filled(pill, CornerRadius::same((h / 2.0).round() as u8), PASTILLE_GRAD_MILIEU);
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
        dessiner_astuce_rail(ui, rects[echeue], items[echeue].astuce);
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

/// Géométrie par couche : les vues à contenu réel — Sprint (E04-REQ-02), Documents et Sessions
/// (slice S2 E04-REQ-03/04) — occupent les dimensions du comp validé (`sprint-panel-drilldown.html`,
/// min(680,92vw) × min(540,86vh)) ; les placeholders D2 restants gardent leur gabarit compact.
/// Même cascade (la pile reste lisible empilée), même ancrage centré.
fn geom_couche(screen: Rect, profondeur: usize, p: f32, couche: Couche) -> Rect {
    let center = screen.center() + egui::vec2(CASCADE_X * p, CASCADE_Y * p) * profondeur as f32;
    match couche {
        // Gabarit commun des panneaux à contenu réel (Sprint S1 ; Documents/Sessions S2).
        Couche::Attente(i) if i == SPRINT || i == DOCUMENTS || i == SESSIONS => Rect::from_center_size(
            center,
            egui::vec2(
                (super::tickets_view::PANNEAU_W * p).min(screen.width() * 0.94),
                (super::tickets_view::PANNEAU_H * p).min(screen.height() * 0.86),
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
        _ => carte_geom(screen, profondeur, p),
    }
}

// --- E06-REQ-01 : sélecteur d'agent inline dans Sessions (roster P3 option A) -------------------------

/// État du panneau Sessions : le corps placeholder honnête E04-REQ-04 survit INTACT ; le sélecteur
/// d'agent remplace le corps SUR PLACE (« ＋ Nouvelle conversation » n'ouvre ni dialog OS ni
/// nouvelle couche — la pile reste peu profonde), « ← Sessions » revient.
pub struct EtatSessions {
    /// Mode sélecteur affiché (corps remplacé sur place).
    pub selecteur: bool,
    /// Ligne surlignée du sélecteur (↑↓ clavier, contrat E06-REQ-01).
    pub selection: usize,
    /// Roster P3 scanné EN DIRECT à l'ouverture du sélecteur (INV-3) : membres à `skill` des
    /// `roster.toml` des modules installés, filtre « skill présent sur disque » (memo Winston).
    pub roster: Vec<bmad_core::Membre>,
}

impl Default for EtatSessions {
    fn default() -> Self {
        Self { selecteur: false, selection: 0, roster: Vec::new() }
    }
}

impl EtatSessions {
    /// « ＋ Nouvelle conversation » : scan live du roster + corps remplacé sur place.
    pub fn entrer_selecteur(&mut self, racine: &std::path::Path) {
        self.roster = bmad_core::scanner_roster(&racine.join(".agents").join("skills")).membres;
        self.selection = 0;
        self.selecteur = true;
    }

    /// « ← Sessions » : revient au corps placeholder (pile inchangée).
    pub fn retour(&mut self) {
        self.selecteur = false;
    }

    pub fn monter(&mut self) {
        self.selection = self.selection.saturating_sub(1);
    }

    pub fn descendre(&mut self) {
        if !self.roster.is_empty() {
            self.selection = (self.selection + 1).min(self.roster.len() - 1);
        }
    }

}

/// Gestes du panneau Sessions remontés au shell (dispatch main.rs).
#[derive(Debug, Default)]
pub struct GestesSessions {
    /// Clic « ＋ Nouvelle conversation ».
    pub nouvelle: bool,
    /// Agent choisi (clic ou Entrée) — index dans [`EtatSessions::roster`].
    pub agent: Option<usize>,
    /// Clic « ← Sessions ».
    pub retour: bool,
}

/// Gestes de TOUTE la pile remontés au shell (dispatch main.rs) : ping Réglages + ✕ (hérités
/// E05), panneau chat (E06), sélecteur Sessions (E06). Le shell ne fait que traduire en
/// [`bmad_engine::EngineCommand`] ou en gestes de pile — logique métier interdite dans bmad-ui.
#[derive(Debug, Default)]
pub struct GestesPile {
    pub clic_ping: bool,
    /// ✕ d'un panneau (Réglages ou chat) — pop du haut de pile, comme Esc.
    pub fermer: bool,
    /// « Envoyer » du chat : texte du composer.
    pub envoyer: Option<String>,
    /// « ■ Arrêter » du chat.
    pub annuler: bool,
    /// « Réessayer » du chat — même tour.
    pub reessayer: bool,
    /// « Ouvrir les Réglages » du bloc vide du chat.
    pub ouvrir_reglages: bool,
    /// Clic carte-suggestion : pré-remplir le composer (+ focus).
    pub prefill: Option<String>,
    /// « ＋ Nouvelle conversation » du panneau Sessions.
    pub nouvelle_conversation: bool,
    /// Agent choisi dans le sélecteur inline — index dans le roster.
    pub agent_choisi: Option<usize>,
    /// « ← Sessions » du sélecteur.
    pub retour_sessions: bool,
}

/// Panneau Sessions HONNÊTE (E04-REQ-04 / INV-2) — contenu statique par construction : rien à
/// watcher, rien à inventer. « — » + hors ligne au vocabulaire des dots E03 (`couleur_dot_sessions`,
/// FAINT statique). E06 : le corps placeholder survit INTACT ; seuls le bouton « ＋ Nouvelle
/// conversation » et l'état sélecteur inline s'ajoutent (boundary de la story S1).
pub fn contenu_sessions() -> (&'static str, &'static str) {
    ("—", "Hors ligne — pas de moteur pour l'instant : aucun état affiché, aucun inventé.")
}

/// Wording FIGÉ du roster vide (EXPERIENCE § sélecteur, mot pour mot) — pas d'impasse rouge.
pub const W_ROSTER_VIDE: &str =
    "Aucun agent trouvé sur le disque — rien à choisir pour l'instant ; le roster réel arrive avec les profils.";
/// Retour « ← Sessions » (contrat E06-REQ-01).
pub const W_RETOUR_SESSIONS: &str = "← Sessions";
/// Bouton d'entrée du flux (contrat E06-REQ-01).
pub const W_NOUVELLE_CONVERSATION: &str = "＋ Nouvelle conversation";

fn peindre_panneau_sessions(ui: &egui::Ui, rect: Rect, etat: &mut EtatSessions, actif: bool) -> GestesSessions {
    let mut gestes = GestesSessions::default();
    let p = ui.pixels_per_point();

    // Frame identique aux panneaux à contenu réel (idiomes S1/E03).
    let r = CornerRadius::same((14.0 * p).round() as u8);
    ui.painter().rect_filled(rect, r, super::PANEL);
    ui.painter().rect_stroke(rect, r, Stroke::new(p, super::LINE), egui::StrokeKind::Middle);

    let pad = 20.0 * p;
    let entree_h = 46.0 * p; // même rangée pastille + titre que Sprint/Documents.
    let corps = Rect::from_min_max(
        pos2(rect.left(), rect.top() + entree_h),
        pos2(rect.right(), rect.bottom() - 32.0 * p),
    );
    let cy_entree = rect.top() + entree_h * 0.5;
    ui.painter().circle_filled(pos2(rect.left() + pad, cy_entree), 6.0 * p, super::ACCENT);
    let galley_titre = ui
        .ctx()
        .fonts(|f| f.layout_no_wrap("Sessions".to_owned(), egui::FontId::new(14.0, egui::FontFamily::Proportional), super::TEXT));
    ui.painter().galley(pos2(rect.left() + pad + 16.0 * p, cy_entree - galley_titre.size().y * 0.5), galley_titre, super::TEXT);
    ui.painter().line_segment(
        [pos2(rect.left(), rect.top() + entree_h), pos2(rect.right(), rect.top() + entree_h)],
        Stroke::new(p, super::LINE),
    );

    // E06 : « ＋ Nouvelle conversation » (primary, en-tête du panneau) — n'ouvre NI dialog OS NI
    // nouvelle couche : le corps est remplacé sur place par le sélecteur (pile peu profonde).
    if actif && !etat.selecteur {
        let g_btn = ui.ctx().fonts(|f| {
            f.layout_no_wrap(W_NOUVELLE_CONVERSATION.to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::TEXT)
        });
        let rect_btn = Rect::from_min_max(
            pos2(rect.right() - pad - g_btn.size().x - 24.0 * p, cy_entree - 14.0 * p),
            pos2(rect.right() - pad, cy_entree + 14.0 * p),
        );
        let r_pill = CornerRadius::same((rect_btn.height() / 2.0).round() as u8);
        let resp = ui.interact(rect_btn, Id::new("sessions_nouvelle"), Sense::click());
        ui.painter().rect_filled(rect_btn, r_pill, if resp.hovered() { super::P2 } else { chat_accent_soft() });
        ui.painter().rect_stroke(rect_btn, r_pill, Stroke::new(p, super::ACCENT.gamma_multiply(0.55)), egui::StrokeKind::Inside);
        ui.painter().galley(
            pos2(rect_btn.center().x - g_btn.size().x * 0.5, rect_btn.center().y - g_btn.size().y * 0.5),
            g_btn,
            super::TEXT,
        );
        if resp.clicked() {
            gestes.nouvelle = true;
        }
    }

    if etat.selecteur {
        peindre_selecteur(ui, corps, etat, actif, &mut gestes);
    } else {
        peindre_corps_placeholder(ui, corps);
    }

    // Pied : même aide Échap que les autres panneaux (idiome carte E03 / S1).
    let pied_cy = rect.bottom() - 16.0 * p;
    let g_aide = ui.ctx().fonts(|f| {
        f.layout_no_wrap("Échap referme · clic hors panneau".to_owned(), egui::FontId::new(10.5, egui::FontFamily::Proportional), super::FAINT)
    });
    ui.painter().galley(pos2(rect.right() - pad - g_aide.size().x, pied_cy - g_aide.size().y * 0.5), g_aide, super::FAINT);

    gestes
}

fn chat_accent_soft() -> egui::Color32 {
    let a = super::ACCENT;
    Color32::from_rgba_unmultiplied(a.r(), a.g(), a.b(), (0.13 * 255.0) as u8)
}

/// Corps placeholder E04-REQ-04 — INTACT (dot FAINT honnête + tiret cadratin + phrase hors
/// ligne) : le comportement « — »/offline survit sans changement avant S2 (boundary de la story).
fn peindre_corps_placeholder(ui: &egui::Ui, corps: Rect) {
    let p = ui.pixels_per_point();
    let (tiret, sous_texte) = contenu_sessions();
    let galley_tiret = ui.ctx().fonts(|f| {
        f.layout_no_wrap(tiret.to_owned(), egui::FontId::new(28.0, egui::FontFamily::Proportional), super::MUTED)
    });
    let cy = corps.center().y;
    ui.painter().circle_filled(
        pos2(corps.center().x - galley_tiret.size().x * 0.5 - 14.0 * p, cy),
        3.5 * p,
        couleur_dot_sessions(), // FAINT statique — INV-2 par construction.
    );
    ui.painter().galley(pos2(corps.center().x - galley_tiret.size().x * 0.5 + 4.0 * p, cy - galley_tiret.size().y * 0.5), galley_tiret, super::MUTED);
    let galley_sous = ui.ctx().fonts(|f| {
        f.layout_no_wrap(sous_texte.to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::FAINT)
    });
    let x_sous = corps.center().x - galley_sous.size().x * 0.5;
    ui.painter().galley(pos2(x_sous, cy + 34.0 * p), galley_sous, super::FAINT);
}

/// Sélecteur inline (contrat E06-REQ-01) : ligne 40 px avatar hue + name(800) + title caption,
/// pastille accent au hover, ↑↓/Entrée/Esc, « ← Sessions » revient ; roster vide = microcopy
/// contractuelle (pas d'impasse rouge).
fn peindre_selecteur(ui: &egui::Ui, corps: Rect, etat: &mut EtatSessions, actif: bool, gestes: &mut GestesSessions) {
    let p = ui.pixels_per_point();
    let pad = 20.0 * p;

    // « ← Sessions » revient (même idiome que l'arborescence du panneau projet).
    let g_retour = ui.ctx().fonts(|f| {
        f.layout_no_wrap(W_RETOUR_SESSIONS.to_owned(), egui::FontId::new(11.5, egui::FontFamily::Proportional), super::MUTED)
    });
    let rect_retour = Rect::from_min_size(pos2(corps.left() + pad, corps.top() + 8.0 * p), egui::vec2(g_retour.size().x + 12.0 * p, 24.0 * p));
    if actif {
        let resp = ui.interact(rect_retour, Id::new("sessions_retour"), Sense::click());
        if resp.hovered() {
            ui.painter().rect_filled(
                rect_retour,
                CornerRadius::same((6.0 * p).round() as u8),
                Color32::from_rgba_unmultiplied(super::ACCENT.r(), super::ACCENT.g(), super::ACCENT.b(), 25),
            );
        }
        if resp.clicked() {
            gestes.retour = true;
        }
    }
    ui.painter().galley(
        pos2(rect_retour.center().x - g_retour.size().x * 0.5, rect_retour.center().y - g_retour.size().y * 0.5),
        g_retour,
        super::MUTED,
    );

    let liste_haut = corps.top() + 40.0 * p;

    // Vide : microcopy contractuelle mot pour mot — pas de bouton, pas d'impasse rouge.
    if etat.roster.is_empty() {
        let g = ui.ctx().fonts(|f| f.layout(W_ROSTER_VIDE.to_owned(), egui::FontId::new(12.0, egui::FontFamily::Proportional), super::MUTED, corps.width() - 2.0 * pad));
        ui.painter().galley(
            pos2(corps.center().x - g.size().x * 0.5, liste_haut + (corps.height() - 40.0 * p - g.size().y) * 0.5),
            g,
            super::MUTED,
        );
        return;
    }

    // Clavier (contrat) : ↑↓ dans la liste, Entrée ouvre — seulement si la couche est au-dessus.
    if actif {
        if ui.input(|i| i.key_pressed(egui::Key::ArrowDown)) {
            etat.descendre();
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::ArrowUp)) {
            etat.monter();
            ui.ctx().request_repaint();
        }
        if ui.input(|i| i.key_pressed(egui::Key::Enter)) {
            gestes.agent = Some(etat.selection);
        }
    }

    // Lignes 40 px : avatar hue + name (800 simulé) + title caption ; hover accent-soft ;
    // la ligne surlignée (clavier) porte le même accent-soft + liseré accent.
    let hauteur_ligne = 40.0 * p;
    // La sélection est BORNÉE aux lignes visibles : la boucle de peinture s'arrête sous le bas
    // du corps — sans cette borne, ↑↓/Entrée/clic pourraient lancer une ligne défilée hors
    // écran (lancer un agent jamais vu à l'écran est honni par le contrat).
    let pas_ligne = hauteur_ligne + 4.0 * p;
    let lignes_visibles = (((corps.max.y - liste_haut) / pas_ligne).floor() as usize).max(1);
    if let Some(dernier) = etat.roster.len().checked_sub(1) {
        etat.selection = etat.selection.min(dernier).min(lignes_visibles - 1);
    }
    for (i, membre) in etat.roster.iter().enumerate() {
        let y = liste_haut + i as f32 * (hauteur_ligne + 4.0 * p);
        let rect = Rect::from_min_size(pos2(corps.left() + pad, y), egui::vec2(corps.width() - 2.0 * pad, hauteur_ligne));
        if rect.min.y >= corps.max.y {
            break; // le sélecteur défile rarement en P3 (9 agents) — au-delà, on s'arrête honnêtement.
        }
        let surlignee = i == etat.selection;
        if actif {
            let resp = ui.interact(rect, Id::new(("sessions_roster", i)), Sense::click());
            if resp.hovered() || surlignee {
                ui.painter().rect_filled(rect, CornerRadius::same((8.0 * p).round() as u8), chat_accent_soft());
            }
            if surlignee {
                ui.painter().rect_stroke(rect, CornerRadius::same((8.0 * p).round() as u8), Stroke::new(p, super::ACCENT.gamma_multiply(0.5)), egui::StrokeKind::Inside);
            }
            if resp.clicked() {
                etat.selection = i;
                gestes.agent = Some(i);
            }
        } else if surlignee {
            ui.painter().rect_filled(rect, CornerRadius::same((8.0 * p).round() as u8), chat_accent_soft());
        }

        // Avatar hue (couleur-data FNV-1a du code — memo Winston pt 3) + initiale.
        let centre = pos2(rect.left() + 20.0 * p, rect.center().y);
        ui.painter().circle_filled(centre, 13.0 * p, super::chat::couleur_avatar(bmad_core::hue_avatar(&membre.code)));
        let initiale = membre.name.chars().next().unwrap_or('?').to_uppercase().collect::<String>();
        let g_init = ui.ctx().fonts(|f| {
            f.layout_no_wrap(initiale, egui::FontId::new(12.0, egui::FontFamily::Proportional), super::BG_DARK)
        });
        ui.painter().galley(pos2(centre.x - g_init.size().x * 0.5, centre.y - g_init.size().y * 0.5), g_init, super::BG_DARK);

        // Nom en graisse max (800 simulé par double tracé) + rôle en caption.
        let x_nom = centre.x + 24.0 * p;
        let g_nom = ui.ctx().fonts(|f| {
            f.layout_no_wrap(membre.name.clone(), egui::FontId::new(13.0, egui::FontFamily::Proportional), super::TEXT)
        });
        ui.painter().galley(pos2(x_nom, rect.center().y - g_nom.size().y - 1.0 * p), g_nom.clone(), super::TEXT);
        ui.painter().galley(pos2(x_nom + 0.5 * p, rect.center().y - g_nom.size().y - 1.0 * p), g_nom, super::TEXT);
        if !membre.title.is_empty() {
            let g_title = ui.ctx().fonts(|f| {
                f.layout_no_wrap(membre.title.clone(), egui::FontId::new(10.5, egui::FontFamily::Proportional), super::MUTED)
            });
            ui.painter().galley(pos2(x_nom, rect.center().y + 2.0 * p), g_title, super::MUTED);
        }
    }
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
    // E06-REQ-01 — panneau chat natif : état porté par l'app + `modele` LIVE des Réglages (le
    // bloc vide est re-évalué à chaque frame — pas d'impasse périmée). `None` = couche Chat non
    // câblée (impossible via le shell). Le 3e élément du tuple (`timeout_s`) n'est plus consommé
    // par la peinture — le wording du timeout cite le littéral figé « 30 s ».
    mut chat: Option<(&mut super::chat::EtatChat, String, u64)>,
    // E06-REQ-01 — état du panneau Sessions (sélecteur inline, roster live).
    sessions: &mut EtatSessions,
    // E06-REQ-01 — instant d'ouverture du chat (tween 120–180 ms sans face-pop) ; `None` = pas
    // de tween (la couche est déjà ouverte depuis longtemps).
    chat_ouvert_at: Option<std::time::Instant>,
) -> GestesPile {
    if nav.couches.is_empty() {
        return GestesPile::default();
    }
    let mut gestes = GestesPile::default();
    let p = ui.pixels_per_point();

    // Peinture après les interactions ci-dessous : painter CLONÉ avec clip REMPLACÉ au screen_rect
    // (`with_clip_rect` INTERSECTE — le même piège documenté côté face-pop E01). Sans ce clone,
    // le backdrop resterait rogné au panneau central et ne couvrirrait ni titlebar, ni rail,
    // ni barre de statut — le comp `.ovl{inset:0}` couvre tout le viewport.
    let n = nav.couches.len();

    // Ordre d'allocation = z-ordre pour egui : `find_closest_within` transe l'égalité de distance
    // par « take the last one = the one on top » (egui 0.31, src/hit_test.rs ; le repli « thin hit »
    // ne vise que ≤ 16 px). Donc : rects des cartes, PUIS backdrop plein écran, PUIS le contenu des
    // panneaux peint ensuite (lignes/fil du Sprint) — un clic sur une ligne gagne donc toujours,
    // et le backdrop bat en retour tout ce qui est dessous dans la pile. L'ancien code allouait le
    // backdrop EN DERNIER : il avalait tous les clics sur le contenu depuis 0.31 (finding Gilles
    // 2026-12-20 — lignes Sprint non cliquables), malgré ce commentaire qui supposait l'inverse.
    for (d, couche) in nav.couches.iter().enumerate() {
        let rect = geom_couche(screen, d, p, *couche);
        ui.interact(rect, Id::new(("couche_carte", d)), Sense::click());
    }
    let clic_backdrop = ui.interact(screen, Id::new("couches_backdrop"), Sense::click()).clicked();

    {
        // Backdrop `.ovl` : rgba(8,10,14,.55) — même token que le face-pop E01 (précédent direct).
        let mut painter = ui.painter().clone();
        painter.set_clip_rect(screen);
        painter.rect_filled(
            screen,
            CornerRadius::ZERO,
            Color32::from_rgba_unmultiplied(8, 10, 14, (0.55 * 255.0) as u8),
        );
        // Une carte par couche en cascade — plus récente dessinée en dernier (dessus de pile).
        for (d, couche) in nav.couches.iter().enumerate() {
            match couche {
                // Slice E04-REQ-02 : la couche Sprint est le premier panneau à CONTENU RÉEL —
                // elle délègue sa peinture entière au module dédié (drill-down paginé au comp
                // validé). SEULE la couche du DESSUS est interactive (pas de navigation invisible).
                Couche::Attente(SPRINT) => {
                    if let Some(vue) = sprint.as_deref_mut() {
                        super::tickets_view::peindre_panneau(ui, geom_couche(screen, d, p, *couche), vue, d + 1 == n);
                        continue;
                    }
                    dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p);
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
                            geom_couche(screen, d, p, *couche),
                            racine_projet,
                            docs_disque,
                            docs_version,
                            etat,
                            d + 1 == n,
                        );
                        continue;
                    }
                    dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p);
                }
                // Slice S2 (E04-REQ-04) : la couche Sessions est un panneau STATIQUE honnête —
                // contenu figé au vocabulaire des dots E03 (INV-2 par construction). E06 : le
                // corps placeholder survit INTACT ; « ＋ Nouvelle conversation » + sélecteur
                // inline s'ajoutent (boundary de la story S1) — gestes remontés au shell.
                Couche::Attente(SESSIONS) => {
                    let retours = peindre_panneau_sessions(ui, geom_couche(screen, d, p, *couche), sessions, d + 1 == n);
                    if retours.nouvelle {
                        gestes.nouvelle_conversation = true;
                    }
                    if let Some(i) = retours.agent {
                        gestes.agent_choisi = Some(i);
                    }
                    if retours.retour {
                        gestes.retour_sessions = true;
                    }
                    continue;
                }
                // E06-REQ-01 — la couche Chat délègue sa peinture entière au module dédié
                // (contrat EXPERIENCE : états K0–K4, règle d'or). SEULE la couche du DESSUS est
                // interactive — mêmes bornes que Sprint/Documents/Réglages.
                Couche::Chat => {
                    if let Some((etat_chat, modele, _timeout_s)) = chat.as_mut() {
                        // Tween d'ouverture 120–180 ms SANS face-pop : fade + montée 12 px
                        // (courbe ease-out CSS standard, idiome face-pop close).
                        let brut = chat_ouvert_at
                            .map(|t| (t.elapsed().as_secs_f32() / super::CHAT_TWEEN_S).clamp(0.0, 1.0))
                            .unwrap_or(1.0);
                        let alpha = super::css_bezier(brut, 0.0, 0.0, 0.2, 1.0);
                        if alpha < 1.0 {
                            ui.ctx().request_repaint(); // le tween tourne : redessiner chaque frame.
                        }
                        let retours = super::chat::peindre_chat(
                            ui,
                            geom_couche(screen, d, p, *couche),
                            etat_chat,
                            &modele,
                            d + 1 == n,
                            alpha,
                        );
                        if retours.envoyer.is_some() {
                            gestes.envoyer = retours.envoyer;
                        }
                        gestes.annuler |= retours.annuler;
                        gestes.reessayer |= retours.reessayer;
                        gestes.ouvrir_reglages |= retours.ouvrir_reglages;
                        if retours.prefill.is_some() {
                            gestes.prefill = retours.prefill;
                        }
                        if retours.fermer {
                            gestes.fermer = true;
                        }
                        continue;
                    }
                    dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p);
                }
                // E05-REQ-01 (slice S1 réglages) : la couche Réglages délègue sa peinture entière
                // au module dédié (contrat figé + persistance). SEULE la couche du DESSUS est
                // interactive — mêmes bornes que Sprint/Documents.
                Couche::Reglages => {
                    if let (Some(etat), Some(ping)) = (reglages.as_deref_mut(), ping.as_deref_mut()) {
                        // Slice S3 (E05-REQ-08) : le retour porte le clic ping ET le clic ✕ —
                        // propagé au shell qui pop la pile sur `fermer`.
                        let retours = super::reglages::peindre_panneau(
                            ui,
                            geom_couche(screen, d, p, *couche),
                            etat,
                            ping,
                            d + 1 == n,
                        );
                        gestes.clic_ping |= retours.clic_ping;
                        gestes.fermer |= retours.fermer;
                        continue;
                    }
                    dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p);
                }
                _ => dessiner_carte(ui, &painter, geom_couche(screen, d, p, *couche), *couche, nav.focus, p),
            }
        }
    }

    // Clic hors de la carte du DESSUS referme le haut de pile (matrice gelée : « Esc ou clic
    // backdrop ») — mécanisme du backdrop face-pop E01 réutilisé ; réponse capturée plus haut car
    // l'allocation du backdrop a remonté avant la peinture (voir commentaire d'ordre ci-dessus).
    if clic_backdrop {
        let top_rect = geom_couche(screen, n - 1, p, nav.couches[n - 1]);
        let outside = match ui.ctx().input(|i| i.pointer.latest_pos()) {
            Some(pt) => !top_rect.contains(pt),
            None => false,
        };
        if outside {
            nav.pop_couche();
            ui.ctx().request_repaint();
        }
    }
    gestes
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
        // Palette : placeholder HONNÊTE de navigation — aucun résultat inventé (INV-2), la
        // recherche sur données réelles est une phase ultérieure du produit.
        Couche::Palette => (
            "Palette de commandes",
            "La recherche portera sur skills et agents réels — ici, placeholder de navigation.",
        ),
        // E05-REQ-01 — repli uniquement si l'état Réglages n'est pas câblé (impossible via le
        // shell, qui le passe toujours) : la vraie peinture vit dans `reglages::peindre_panneau`.
        Couche::Reglages => ("Réglages", "Configuration du serveur d'inférence."),
        // E06 — repli uniquement si l'état chat n'est pas câblé (impossible via le shell, qui le
        // passe toujours) : la vraie peinture vit dans `chat::peindre_chat`.
        Couche::Chat => ("Conversation", "Le panneau chat natif s'ouvre au-dessus de Sessions."),
    };

    let pad = 26.0 * p;
    // Rangée 1 : pastille accent + titre (idiome carte face-pop E01).
    let rang1_cy = rect.top() + pad + 8.0 * p;
    painter.circle_filled(pos2(rect.left() + pad, rang1_cy), 6.0 * p, super::ACCENT);
    let g_titre = ui.ctx().fonts(|f| {
        f.layout_no_wrap(titre.to_owned(), egui::FontId::new(15.0, egui::FontFamily::Proportional), super::TEXT)
    });
    painter.galley(pos2(rect.left() + pad + 16.0 * p, rang1_cy - g_titre.size().y / 2.0), g_titre, super::TEXT);

    // Champ de recherche dessiné (palette uniquement) — ancre du stop focus `ChampPalette`.
    let champ = if matches!(couche, Couche::Palette) {
        let champ_rect = Rect::from_min_size(
            pos2(rect.left() + pad, rect.top() + pad + 40.0 * p),
            egui::vec2(rect.width() - 2.0 * pad, 36.0 * p),
        );
        painter.rect_filled(champ_rect, CornerRadius::same((10.0 * p).round() as u8), super::BG_DARK);
        painter.rect_stroke(
            champ_rect,
            CornerRadius::same((10.0 * p).round() as u8),
            Stroke::new(p, super::LINE),
            egui::StrokeKind::Middle,
        );
        let g_ph = ui.ctx().fonts(|f| {
            f.layout_no_wrap(
                "Rechercher skills, agents…".to_owned(),
                egui::FontId::new(12.0, egui::FontFamily::Proportional),
                super::FAINT,
            )
        });
        painter.galley(
            pos2(champ_rect.left() + 14.0 * p, champ_rect.center().y - g_ph.size().y / 2.0),
            g_ph,
            super::FAINT,
        );
        // Focus ring clavier sur le champ quand la navigation clavier l'y a amené (E03-REQ-06).
        if focus == Some(Stop::ChampPalette) {
            painter.rect_stroke(
                champ_rect.expand(FOCUS_RING_W * p),
                CornerRadius::same(((10.0 + FOCUS_RING_W) * p).round() as u8),
                Stroke::new(FOCUS_RING_W * p, super::ACCENT),
                egui::StrokeKind::Middle,
            );
        }
        champ_rect
    } else {
        rect // pas de champ : le corps suit la rangée 1.
    };

    // Corps honnête sous le champ (palette) ou sous le titre (placeholder).
    let y_corps = if matches!(couche, Couche::Palette) { champ.bottom() + 16.0 * p } else { rang1_cy + 26.0 * p };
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

    /// E03-REQ-04 / RAIL_HAPPY (structure) : largeur contractuelle 64 px, sept icônes dans l'ordre
    /// du comp, Réglages EN DERNIER (ancré en bas).
    #[test]
    fn rail_structure_selon_comp() {
        assert_eq!(RAIL_WIDTH, 64.0);
        // Contrat tooltips (EXPERIENCE.md « popup custom 150 ms » — même délai que le catalogue).
        assert!((crate::TOOLTIP_DELAY_S - 0.15).abs() < f64::EPSILON);
        let items = items();
        assert_eq!(items.len(), NB_ITEMS);
        assert!(items[TABLE_RONDE].attente.is_none() && items[REGLAGES].attente.is_none());
        assert!(items[SKILLS].attente.is_some() && items[AGENTS].attente.is_some());
        assert!(items[SPRINT].attente.is_some() && items[SESSIONS].attente.is_some());
        assert!(items[DOCUMENTS].attente.is_some());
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

        // Rail visible : 7 icônes.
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

    /// E03-REQ-04 / INV-2 — SESSIONS_DOT_HONNETE : le dot Sessions n'utilise JAMAIS les couleurs
    /// « preuve » (vert disponible, accent live) sans moteur ; astuce sans compteur inventé.
    #[test]
    fn sessions_honnete_sans_moteur() {
        let dot = couleur_dot_sessions();
        assert_ne!(dot, super::super::GREEN);
        assert_ne!(dot, super::super::ACCENT);

        let astuce = items()[SESSIONS].astuce;
        // Aucun chiffre inventé (« 2 en cours » du comp est retiré), statut honnête annoncé.
        // Slice S2 (E04-REQ-04) : la couche n'est plus « à venir » mais un panneau offline réel —
        // le statut honnête (moteur absent) doit figurer dans l'astuce, jamais un chiffre.
        assert!(!astuce.chars().any(|c| c.is_ascii_digit()), "astuce Sessions : {astuce}");
        assert!(astuce.contains("hors ligne") || astuce.contains("moteur"), "statut honnête dans l'astuce : {astuce}");
    }

    /// E04-REQ-04 — SESSIONS_PANEL_HONNETE : le contenu du panneau Sessions est figé au contrat
    /// « — » / hors ligne sans aucun état inventé (INV-2) ; le tiret contractuel ne peut pas
    /// dériver vers un chiffre ou une activité fabriquée.
    #[test]
    fn sessions_panneau_contenu_figé_honnete() {
        let (tiret, sous_texte) = contenu_sessions();
        assert_eq!(tiret, "—", "le tiret cadratin est LE contrat visuel de l'état vide");
        assert!(!sous_texte.chars().any(|c| c.is_ascii_digit()), "aucun chiffre dans le sous-texte : {sous_texte}");
        assert!(sous_texte.contains("moteur") && (sous_texte.contains("inventé")), "honnêteté explicite : {sous_texte}");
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
                    let mut sessions = EtatSessions::default();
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
                        &mut sessions,
                        None,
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
                    let mut sessions = EtatSessions::default();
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
                        &mut sessions,
                        None,
                    );
                });
            },
        );
        assert!(nav.couches.is_empty(), "clic hors de la carte → la couche du dessus se referme");
    }

    /// E05-REQ-08 CLOSE_X — le ✕ de l'en-tête du comp remonte `fermer` (le shell pop la pile,
    /// même effet qu'Esc) ; un clic ailleurs dans l'en-tête ne ferme pas.
    #[test]
    fn clic_x_referme_la_couche_reglages() {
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
        // Géométrie OQ1 : min(1560,98vw)=1254.4 × min(840,90vh)=720, centrée dans 1280×800.
        let carte = egui::Rect::from_center_size(screen.center(), egui::vec2(1254.4, 720.0));
        let xbtn = super::super::reglages::rect_fermer(carte, 1.0);
        // `Context::run` renvoie FullOutput : les gestes sont capturés par la closure. Les clics
        // sont routés avec les rects du pass PRÉCÉDENT (egui 0.31 « widget interaction happens at
        // the start of the pass ») — une frame de chauffe sans événement précède chaque clic.
        let run = |ctx: &egui::Context,
                  nav: &mut NavState,
                  etat: &mut super::super::reglages::EtatReglages,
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
                        let mut sessions = EtatSessions::default();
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
                            None,
                            &mut sessions,
                            None,
                        );
                    });
                },
            );
        };

        // 0) Frame de chauffe : pose les rects du pass précédent pour le routage des clics.
        let mut ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, &docs, vec![], &mut ret);

        // 1) Clic sur le ✕ → fermer remonté ; le shell (même pop qu'Esc) referme la couche.
        run(
            &ctx,
            &mut nav,
            &mut etat,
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
        run(&ctx, &mut nav, &mut etat, &docs, vec![], &mut ret); // chauffe (pile re-ouverte).
        ret = GestesPile::default();
        run(
            &ctx,
            &mut nav,
            &mut etat,
            &docs,
            vec![clic(pos2(carte.left() + 60.0, carte.top() + 20.0), true), clic(pos2(carte.left() + 60.0, carte.top() + 20.0), false)],
            &mut ret,
        );
        assert!(!ret.fermer, "clic hors ✕ : la couche reste");
        assert_eq!(nav.couches, vec![Couche::Reglages]);
    }

    /// E06-REQ-01 — gestes du sélecteur d'agent : « ＋ Nouvelle conversation » remonte le geste,
    /// ↑↓ déplacent la sélection, la sélection est bornée aux lignes visibles, `Entrée` lance la
    /// ligne surlignée, « ← Sessions » revient ; Esc referme la couche (routage chrome, main.rs).
    #[test]
    fn selecteur_sessions_gestes() {
        let ctx = egui::Context::default();
        let screen = egui::Rect::from_min_size(pos2(0.0, 0.0), egui::vec2(1280.0, 800.0));
        let mut nav = NavState::default();
        nav.ouvrir_couche(SESSIONS);
        let docs = super::super::documents_view::DocsDisque::Ok(vec![]);
        let mut etat = EtatSessions::default();

        // Géométrie : panneau min(680,94vw)×min(540,86vh) centré dans 1280×800 (p=1) →
        // (300,130)–(980,670) ; corps = top+46 .. bottom-32 → (300,176)–(980,638) ; liste_haut
        // = corps.top+40 = 216 ; pas de ligne 44 → 9 lignes visibles → sélection bornée à 8.
        let rect = egui::Rect::from_center_size(screen.center(), egui::vec2(680.0, 540.0));
        let corps = egui::Rect::from_min_max(
            pos2(rect.left(), rect.top() + 46.0),
            pos2(rect.right(), rect.bottom() - 32.0),
        );
        let clic = |p: egui::Pos2, pressed: bool| egui::Event::PointerButton {
            pos: p,
            button: egui::PointerButton::Primary,
            pressed,
            modifiers: egui::Modifiers::default(),
        };
        let touche = |k: egui::Key, pressed: bool| egui::Event::Key {
            key: k,
            physical_key: Some(k),
            pressed,
            repeat: false,
            modifiers: egui::Modifiers::default(),
        };

        // Les clics sont routés avec les rects du pass PRÉCÉDENT : une frame de chauffe précède
        // chaque clic (même discipline que `clic_x_referme_la_couche_reglages`).
        let run = |ctx: &egui::Context,
                  nav: &mut NavState,
                  etat: &mut EtatSessions,
                  events: Vec<egui::Event>,
                  retours: &mut GestesPile| {
            let _ = ctx.run(
                egui::RawInput { screen_rect: Some(screen), events, ..Default::default() },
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
                            None,
                            Some(&mut ping),
                            None,
                            etat,
                            None,
                        );
                    });
                },
            );
        };

        // 0) Frame de chauffe : placeholder peint + bouton « ＋ Nouvelle conversation ».
        let mut ret = GestesPile::default();
        run(&ctx, &mut nav, &mut etat, vec![], &mut ret);
        assert!(!etat.selecteur, "le sélecteur est fermé au départ");

        // 1) Clic sur « ＋ Nouvelle conversation » (bord droit de la rangée d'entrée) → geste.
        let bouton = pos2(rect.right() - 25.0, rect.top() + 23.0);
        run(&ctx, &mut nav, &mut etat, vec![clic(bouton, true), clic(bouton, false)], &mut ret);
        assert!(ret.nouvelle_conversation, "clic « ＋ Nouvelle conversation » → geste remonté");

        // Le shell (main.rs) répond par `entrer_selecteur` : roster live + corps remplacé sur place.
        etat.roster = (0..20)
            .map(|i| bmad_core::Membre {
                code: format!("agent-{i}"),
                name: format!("Agent {i}"),
                title: format!("rôle {i}"),
                skill: format!("skill-{i}"),
            })
            .collect();
        etat.selecteur = true;
        etat.selection = 0;

        // 2) Frame de chauffe : le sélecteur est peint (9 lignes visibles sur 20 membres).
        run(&ctx, &mut nav, &mut etat, vec![], &mut ret);

        // 3) ↑↓ déplacent la sélection dans la liste.
        run(&ctx, &mut nav, &mut etat, vec![touche(egui::Key::ArrowDown, true)], &mut ret);
        assert_eq!(etat.selection, 1, "↓ déplace la sélection");
        run(&ctx, &mut nav, &mut etat, vec![touche(egui::Key::ArrowUp, true)], &mut ret);
        assert_eq!(etat.selection, 0, "↑ remonte la sélection");

        // 4) La sélection est bornée aux lignes visibles : 19 → 8 (lancer une ligne défilée
        // hors écran est honni par le contrat — la boucle de peinture s'arrête sous le corps).
        etat.selection = 19;
        run(&ctx, &mut nav, &mut etat, vec![], &mut ret);
        assert_eq!(etat.selection, 8, "sélection bornée aux lignes visibles");

        // 5) `Entrée` lance la ligne surlignée.
        run(&ctx, &mut nav, &mut etat, vec![touche(egui::Key::Enter, true)], &mut ret);
        assert_eq!(ret.agent_choisi, Some(8), "Entrée → agent_choisi = ligne visible");

        // 6) « ← Sessions » revient au corps placeholder (shell : `sessions.retour()`).
        let retour = pos2(corps.left() + 25.0, corps.top() + 20.0);
        run(&ctx, &mut nav, &mut etat, vec![], &mut ret); // chauffe (sélecteur re-peint).
        run(&ctx, &mut nav, &mut etat, vec![clic(retour, true), clic(retour, false)], &mut ret);
        assert!(ret.retour_sessions, "clic « ← Sessions » → geste remonté");
        etat.retour(); // le shell consomme ainsi (dispatch main.rs).
        assert!(!etat.selecteur, "« ← Sessions » : le corps placeholder revient");

        // 7) Esc referme la couche — routage chrome (main.rs `nav.pop_couche()`) : on simule la
        // consommation du shell, la pile revient vide comme au clavier.
        nav.pop_couche();
        assert!(nav.couches.is_empty(), "Esc : la couche Sessions se referme");
    }
}
