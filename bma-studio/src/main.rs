//! BMAStudio — shell eframe du cockpit natif.
//!
//! E01-REQ-01 : fenêtre unique, sans décoration du gestionnaire de fenêtres ;
//! le chrome est dessiné par l'app (titlebar app-drawn dans ce slice).

use egui::{pos2, Color32, CornerRadius, Id, Rect, Sense, Stroke};

// Tokens transplantés tels quels depuis `_bmad-output/prototypes/bmad-studio/DESIGN.md`
// (valeurs confirmées par le comp v2 `dashboard-native.html`).
const BG_DARK: Color32 = Color32::from_rgb(0x0f, 0x11, 0x15); // --bg
const SOFT: Color32 = Color32::from_rgb(0x14, 0x17, 0x1d); // --soft (fond titlebar)
const LINE: Color32 = Color32::from_rgb(0x2a, 0x2f, 0x3b); // --line (bordure basse ; thumb scrollbar au slice suivant)
const P2: Color32 = Color32::from_rgb(0x20, 0x24, 0x2e); // --p2 (hover boutons fenêtre)
const TEXT: Color32 = Color32::from_rgb(0xe8, 0xeb, 0xf0); // --text
const FAINT: Color32 = Color32::from_rgb(0x5f, 0x68, 0x78); // --faint (icônes au repos)
const ACCENT: Color32 = Color32::from_rgb(0x5a, 0xa2, 0xff); // --accent (halo du mark)
// Hover du bouton close : `.wbtn.close:hover` du comp.
const CLOSE_HOVER_BG: Color32 = Color32::from_rgb(0x5a, 0x2b, 0x2b);
const CLOSE_HOVER_TEXT: Color32 = Color32::from_rgb(0xff, 0xd9, 0xd9);

// Scrollbar overlay contractuelle (comp `::-webkit-scrollbar`) : fente 8 px,
// rail transparent, thumb pilule `--line` (= LINE) avec la bordure 2 px `--bg`
// du comp retirée des deux côtés — bande ~4 px centrée dans la fente.
const SB_SLOT: f32 = 8.0;
const SB_BORDER: f32 = 2.0;
/// Longueur minimale (points) du thumb pour rester saisissable quand le contenu déborde beaucoup.
const SB_THUMB_MIN_LEN: f32 = 32.0;

/// Hauteur contractuelle de la titlebar (comp : `.titlebar{height:40px}`).
const TITLEBAR_HEIGHT: f32 = 40.0;

/// Délai de survol avant affichage du tooltip custom (EXPERIENCE.md : « popup custom
/// 150 ms » — le comp CSS affiche son `::before` sans délai ; le contrat UX tranche
/// pour les ~150 ms), en secondes.
const TOOLTIP_DELAY_S: f64 = 0.15;

fn main() -> eframe::Result {
    let viewport = egui::ViewportBuilder::default()
        .with_decorations(false) // frameless : aucun chrome OS visible
        .with_title("BMAStudio")
        .with_inner_size([1280.0, 800.0]);

    let options = eframe::NativeOptions {
        viewport,
        renderer: eframe::Renderer::Wgpu,
        ..Default::default()
    };

    eframe::run_native("BMAStudio", options, Box::new(|cc| {
        // Les petits cercles pleins passent sinon par le chemin « prerasterized discs »
        // d'epaint (quad texturé) qui rendait notre mark en CARRÉ au lieu d'un rond
        // (vérifié sur captures — constat visuel E01-REQ-02). Géométrie réelle à la place.
        cc.egui_ctx.tessellation_options_mut(|o| o.prerasterized_discs = false);
        Ok(Box::<BmaStudioApp>::default())
    }))
}

/// État du tooltip custom en cours (E01-REQ-05) : quel déclencheur est survolé et
/// depuis quand — le popup ne s'affiche qu'après TOOLTIP_DELAY_S de survol continu.
struct TipState {
    hovered: Option<usize>,
    since: std::time::Instant,
}

impl Default for TipState {
    fn default() -> Self {
        Self { hovered: None, since: std::time::Instant::now() }
    }
}

/// Placeholder neutre : fond sombre, aucune logique métier (non-goal epic).
#[derive(Default)]
struct BmaStudioApp {
    /// Offset vertical de la liste démo (points), clampé [0, contenu−vue] à chaque frame.
    scroll_offset: f32,
    tip: TipState,
}

impl eframe::App for BmaStudioApp {
    fn update(&mut self, ctx: &egui::Context, _frame: &mut eframe::Frame) {
        draw_titlebar(ctx);

        egui::CentralPanel::default()
            .frame(egui::Frame::new().fill(BG_DARK))
            .show(ctx, |ui| {
                let rect = ui.available_rect_before_wrap();
                let Self { scroll_offset, tip, .. } = self;
                draw_demo_surface(ui, rect, scroll_offset, tip);
            });
    }
}

/// Surface démo scrollable + scrollbar overlay dessinée par l'app (contrat UX :
/// 8 px, rail transparent, thumb pilule `--line`, jamais de barre système — rendu
/// wgpu/egui intégral). Liste volontairement longue pour dépasser la vue ;
/// aucune logique métier derrière (non-goal epic).
fn draw_demo_surface(ui: &mut egui::Ui, rect: Rect, offset: &mut f32, tip: &mut TipState) {
    let p = ui.pixels_per_point();

    const ROWS: usize = 48;
    let row_h = 36.0 * p;
    let caption_h = 72.0 * p;
    let content_h = caption_h + (ROWS as f32) * row_h;
    let view_h = rect.height();

    // La molette ne scrolle que pointeur posé sur la surface ; le drag du thumb porte son propre delta.
    // Ctrl/Cmd+molette est l'idiome zoom (egui comme navigateur) — ce geste ne doit pas
    // scroller la liste : `raw_scroll_delta` s'accumule avant ce filtrage chez egui,
    // donc on écarte nous-mêmes le cas zoom.
    let surf_resp = ui.interact(rect, Id::new("demo_surface"), Sense::hover());
    if surf_resp.hovered() {
        let zoom_mod = ui.input(|i| i.modifiers.command || i.modifiers.ctrl);
        if !zoom_mod {
            *offset -= ui.input(|i| i.raw_scroll_delta.y);
        }
    }

    let overflow = (content_h - view_h).max(0.0);
    *offset = offset.clamp(0.0, overflow);

    // E01-REQ-05 : déclencheur hover détecté ce frame (une seule ligne par frame).
    let mut hovered_now: Option<usize> = None;

    // Contenu peint avec le painter rogné à la surface : les lignes défilent contre l'offset.
    {
        let clipped = ui.painter().with_clip_rect(rect);

        // Caption de démo (scrolle avec la liste) ; ignorée une fois entièrement
        // sortie par le haut de la surface.
        let y0 = rect.top() - *offset;
        if y0 + caption_h > rect.top() {
            clipped.text(
                pos2(rect.left() + 16.0 * p, y0 + 24.0 * p),
                egui::Align2::LEFT_CENTER,
                "Démo du shell P1",
                egui::FontId::new(15.0, egui::FontFamily::Proportional),
                TEXT,
            );
            clipped.text(
                pos2(rect.left() + 16.0 * p, y0 + 46.0 * p),
                egui::Align2::LEFT_CENTER,
                "Liste scrollable — la scrollbar est dessinée par l'app",
                egui::FontId::new(12.0, egui::FontFamily::Proportional),
                FAINT,
            );
        }

        // Lignes visibles uniquement : bornes calculées depuis l'offset courant.
        let first = (((*offset - caption_h) / row_h).floor().max(0.0)) as usize;
        let last = (((( *offset + view_h - caption_h) / row_h).ceil()).min(ROWS as f32)) as usize;
        for i in first..last {
            let y_top = rect.top() + caption_h + (i as f32) * row_h - *offset;
            clipped.text(
                pos2(rect.left() + 16.0 * p, y_top + row_h / 2.0),
                egui::Align2::LEFT_CENTER,
                format!("Entrée de démo {:02} / {:02}", i + 1, ROWS),
                egui::FontId::new(13.5, egui::FontFamily::Proportional),
                TEXT,
            );
            // Séparateur discret en token --line (même bordure que la titlebar).
            clipped.line_segment(
                [pos2(rect.left() + 16.0 * p, y_top + row_h), pos2(rect.right(), y_top + row_h)],
                Stroke::new(p, LINE),
            );

            // E01-REQ-05 : déclencheur du tooltip — rect de survol propre à chaque
            // ligne (peinture et interaction séparées ; la liste reste 100 % app-drawn).
            // La fente de la scrollbar est exclue pour que le survol/drag du thumb ne
            // lève pas de popup par-dessus le geste.
            let trigger = Rect::from_min_max(
                pos2(rect.left(), y_top),
                pos2(rect.right() - SB_SLOT * p, y_top + row_h),
            )
            .intersect(rect);
            if trigger.is_positive() {
                let resp = ui.interact(trigger, Id::new(("demo_row", i)), Sense::hover());
                if resp.hovered() {
                    hovered_now = Some(i);
                }
            }
        }
    }

    // Thumb overlay : rien n'est peint sous lui (rail transparent comme le comp).
    if overflow > 0.5 {
        let slot_w = SB_SLOT * p;
        let inset = SB_BORDER * p;
        let track_top = rect.top() + inset;
        let track_len = (rect.bottom() - rect.top()) - 2.0 * inset;
        // Proportion vue/contenu comme le navigateur ; plancher de saisie borné par la piste.
        let thumb_len =
            ((view_h / content_h) * track_len).clamp(SB_THUMB_MIN_LEN.min(track_len), track_len);
        let travel = (track_len - thumb_len).max(1.0);
        let ty = track_top + (*offset / overflow) * (track_len - thumb_len);

        // Interaction ENREGISTRÉE avant la peinture : le drag du thumb porte son propre delta.
        let x_right = rect.right() - inset;
        let thumb_rect = Rect::from_min_max(
            pos2(rect.right() - slot_w + inset, ty),
            pos2(x_right, (ty + thumb_len).min(track_top + track_len)),
        );
        let resp = ui.interact(thumb_rect, Id::new("demo_scrollbar_thumb"), Sense::drag());
        if resp.dragged() {
            *offset += resp.drag_delta().y * (overflow / travel);
            *offset = offset.clamp(0.0, overflow);
        }

        // Pilule token --line ; rayon = demi-largeur (comp `border-radius:99px`).
        let thumb_w = x_right - thumb_rect.left();
        ui.painter().rect_filled(
            thumb_rect,
            CornerRadius::same((thumb_w / 2.0) as u8),
            LINE,
        );
    }

    // --- Tooltip custom (E01-REQ-05) : délai de survol puis popup dessiné par l'app.
    // Machine à états minimale : entrée dans un déclencheur → horodatage ; sortie ou
    // changement de déclencheur → masquage immédiat ; affichage après 150 ms continus.
    match hovered_now {
        Some(i) if tip.hovered != Some(i) => {
            tip.hovered = Some(i);
            tip.since = std::time::Instant::now();
        }
        None => tip.hovered = None,
        _ => {}
    }
    if let Some(idx) = tip.hovered {
        let elapsed = tip.since.elapsed().as_secs_f64();
        if elapsed < TOOLTIP_DELAY_S {
            // Pointeur immobile : aucune frame ne suivrait des événements souris ;
            // réveiller l'app juste pour que le délai s'écoule jusqu'au bout.
            ui.ctx().request_repaint_after(std::time::Duration::from_millis(
                ((TOOLTIP_DELAY_S - elapsed) * 1000.0) as u64 + 8,
            ));
        } else {
            // Rect écran courant de la ligne déclencheur (dépend du scroll).
            let y_top = rect.top() + caption_h + (idx as f32) * row_h - *offset;
            let anchor = Rect::from_min_max(
                pos2(rect.left(), y_top),
                pos2(rect.right() - SB_SLOT * p, y_top + row_h),
            );
            if anchor.intersect(rect).is_positive() {
                draw_demo_tooltip(ui, anchor, rect, &format!("Entrée {:02} / {} — tooltip custom ~150 ms", idx + 1, ROWS));
            }
        }
    }
}

/// Popup du tooltip custom (E01-REQ-05), tokens du comp `[data-tip]:hover::before`
/// (`dashboard-native.html`) : fond `--p2`, bordure 1 px `--line`, texte `--text`,
/// padding 5×11, radius 8, une seule ligne. Positionné sous le déclencheur aligné à
/// gauche avec un décalage de 12 px (le comp rail le pose à droite ; ici les lignes
/// sont pleine largeur), retourné au-dessus si la place manque en bas, et clampé
/// dans la surface. Aucun widget egui natif (`on_hover_text`) n'est utilisé : le
/// popup est entièrement peint par l'app — conformément au contrat « aucun tooltip
/// OS natif ». Écart acté : le comp impose `font-weight:600` ; egui n'a pas de graisse
/// par FontId et aucune police semibold n'est embarquée ici — rendu au poids régulier,
/// exact aux vues (finding F2 slice 5, différé).
fn draw_demo_tooltip(ui: &egui::Ui, anchor: Rect, bounds: Rect, text: &str) {
    let p = ui.pixels_per_point();
    let galley = ui.ctx().fonts(|f| {
        f.layout_no_wrap(
            text.to_owned(),
            egui::FontId::new(11.0, egui::FontFamily::Proportional),
            TEXT,
        )
    });
    let size = galley.size() + egui::vec2(22.0 * p, 10.0 * p); // padding comp 5 px × 11 px
    let gap = 6.0 * p;
    let x = (anchor.left() + 12.0 * p).clamp(bounds.left(), (bounds.right() - size.x).max(bounds.left()));
    let below = anchor.bottom() + gap;
    let y = if below + size.y <= bounds.bottom() {
        below
    } else {
        (anchor.top() - gap - size.y).max(bounds.top())
    };
    let popup = Rect::from_min_size(pos2(x, y), size);

    // Ombre du comp `0 14px 30px rgba(0,0,0,.4)` : egui n'a pas de flou ; comme pour
    // le halo du mark (slice REQ-02) l'approximation retenue est l'omission — un quad
    // noir dur rendrait pire que le comp. À revalider au gate sensoriel, exact aux vues.
    ui.painter().rect_filled(popup, CornerRadius::same((8.0 * p).round() as u8), P2);
    ui.painter().rect_stroke(
        popup,
        CornerRadius::same((8.0 * p).round() as u8),
        Stroke::new(p, LINE),
        egui::StrokeKind::Middle,
    );
    // `Painter::galley` ancre son texte par le coin SUPÉRIEUR GAUCHE du galley (TextShape
    // translaté sans Align2 — finding F1 slice 5) : padding comp 5 px en haut, symétrique
    // avec size.y = galley_h + 10p.
    let text_pos = pos2(popup.min.x + 11.0 * p, popup.min.y + 5.0 * p);
    ui.painter().galley(text_pos, galley, TEXT);
}

/// Titlebar app-drawn (E01-REQ-02/03) : mark + titre à gauche, minimize/maximize/
/// close à droite ; chaque bouton accomplit son action OS réelle via ViewportCommand,
/// et la zone centrale déplace la fenêtre via StartDrag.
fn draw_titlebar(ctx: &egui::Context) {
    egui::TopBottomPanel::top("titlebar")
        .exact_height(TITLEBAR_HEIGHT)
        .show_separator_line(false) // bordure basse tracée à la main en token --line
        .frame(
            egui::Frame::new()
                .fill(SOFT)
                .inner_margin(egui::Margin {
                    left: 16, // comp : `padding: 0 8px 0 16px`
                    right: 8,
                    ..egui::Margin::ZERO
                }),
        )
        .show(ctx, |ui| {
            let p = ui.pixels_per_point();

            // Zone drag centrale (E01-REQ-03) : le pressage gauche dans la bande
            // déclenche un déplacement OS de la fenêtre (`_NET_WM_MOVERESIZE` en X11,
            // `xdg_toplevel._move` en Wayland), avec tout son contenu solidaire.
            // Rect pris depuis l'aire du viewport pleine largeur (même source que la
            // bordure tracée plus bas) : `ui.min_rect()` serait amputé des marges internes
            // 16/8 px, laissant deux colonnes de mort aux bords. Enregistrée AVANT les
            // widgets : alloués ensuite, ils gardent la priorité au pointeur (boutons
            // fenêtre toujours cliquables par-dessus).
            let avail = ui.ctx().available_rect();
            let drag_zone = egui::Rect::from_min_max(
                avail.min,
                egui::pos2(avail.max.x, avail.min.y + TITLEBAR_HEIGHT),
            );
            let drag_resp = ui.interact(drag_zone, egui::Id::new("titlebar_drag_zone"), egui::Sense::click());
            // StartDrag attend le bouton gauche pressé immédiatement avant l'appel.
            // `is_pointer_button_down_on` est résolu par la priorité des widgets (faux
            // sur un bouton fenêtre) mais ne filtre PAS le bouton : le front montant
            // n'est armé que s'il y a eu pressage PRIMAIRE ce frame, sinon winit
            // enverrait un MOVERESIZE « Button 1 » pour un pressage droit.
            let primary_press = ctx.input(|i| {
                i.events.iter().any(
                    |e| matches!(
                        e,
                        egui::Event::PointerButton {
                            pressed: true,
                            button: egui::PointerButton::Primary,
                            ..
                        }
                    ),
                )
            });
            let down = drag_resp.is_pointer_button_down_on();
            let was_down = ui
                .data_mut(|d| d.get_temp::<bool>(egui::Id::new("titlebar_drag_was_down")))
                .unwrap_or(false);
            if down && !was_down && primary_press {
                ctx.send_viewport_cmd(egui::ViewportCommand::StartDrag);
            }
            ui.data_mut(|d| d.insert_temp(egui::Id::new("titlebar_drag_was_down"), down));

            // Une seule rangée horizontale : les éléments de gauche allouent depuis le
            // curseur, puis l'enfant RTL reçoit la largeur restante et colle ses boutons
            // au bord droit. Deux enfants de layout frères (titre d'abord) faisaient
            // disparaître le second — piège vérifié visuellement sur build réel.
            ui.horizontal_centered(|ui| {
                draw_logo_mark(ui); // mark : comp `.logo-mark`
                ui.add_space(10.0 * p);
                ui.label(egui::RichText::new("BMAStudio").strong().color(TEXT));
                ui.label(
                    egui::RichText::new("BMad Method cockpit · BMAD-UX")
                        .color(FAINT)
                        .size(12.0),
                );

                // Boutons fenêtre à droite ; ordre de push inversé car layout RTL.
                let maximized = ctx.input(|i| i.viewport().maximized.unwrap_or(false));
                ui.with_layout(egui::Layout::right_to_left(egui::Align::Center), |ui| {
                    // Le comp n'a que `.wctl{gap:2px}` ; sans ce zero, l'item_spacing
                    // par défaut d'egui s'ajoute au gap (mesuré 52 px entre centres,
                    // au lieu des 44 attendus — vérifié sur captures).
                    ui.spacing_mut().item_spacing.x = 0.0;
                    if window_button(ui, egui::Id::new("wbtn_close"), IconKind::Close) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Close);
                    }
                    ui.add_space(2.0 * p); // comp : `.wctl{gap:2px}`
                    if window_button(ui, egui::Id::new("wbtn_maximize"), IconKind::Maximize) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Maximized(!maximized));
                    }
                    ui.add_space(2.0 * p);
                    if window_button(
                        ui,
                        egui::Id::new("wbtn_minimize"),
                        IconKind::Minimize,
                    ) {
                        ctx.send_viewport_cmd(egui::ViewportCommand::Minimized(true));
                    }
                });
            });

            // Bordure basse pleine largeur (comp : `border-bottom: 1px solid var(--line)`).
            // Tracée depuis l'aire disponible du viewport, pas le rect de contenu du panneau
            // (amputé des marges internes left/right), en fin de closure pour passer au-dessus.
            let y = avail.min.y + TITLEBAR_HEIGHT - 0.5 * p;
            ui.painter().line_segment(
                [egui::pos2(avail.min.x, y), egui::pos2(avail.max.x, y)],
                Stroke::new(p, LINE),
            );
        });
}

/// Pastille accent du mark (comp `.logo-mark`) : gradient deep→glow approximé par un
/// aplati dans la famille + halo doux ; le gradient exact revient avec les vues (P2).
fn draw_logo_mark(ui: &mut egui::Ui) {
    let p = ui.pixels_per_point();
    let size = 20.0 * p; // comp : `width/height: 20px`
    let (_rect, _resp) = ui.allocate_exact_size(egui::vec2(size, size), Sense::hover());
    // Peintre global sans clip : le halo (r > allocation) doit déborder comme un
    // `box-shadow` du comp ; painter_at aurait rogné le rond dans l'allocation.
    let painter = ui.painter();
    let center = _rect.center();
    // Halo du comp : `box-shadow: 0 0 14px rgba(90,162,255,.45)` en token --accent.
    // Pas d'ombre floutée en egui : un disque plein à .45 brûlerait le rendu ;
    // alpha rabaissé à ~30 % pour approcher la tombée du flou (approx actée).
    let halo = Color32::from_rgba_unmultiplied(ACCENT.r(), ACCENT.g(), ACCENT.b(), 76);
    painter.circle_filled(center, size / 2.0 + 3.0 * p, halo);
    // Core : teinte médiane deep→glow (#4FA0F0).
    painter.circle_filled(center, size / 2.0, Color32::from_rgb(0x4f, 0xa0, 0xf0));
}

#[derive(Clone, Copy)]
enum IconKind {
    Minimize,
    Maximize,
    Close,
}

/// Bouton de fenêtre 42×28 r7 (comp `.wbtn`) : fond transparent au repos, hover `--p2`
/// (close : fond `#5A2B2B`, icône `#FFD9D9`). Renvoie vrai si cliqué ce frame.
fn window_button(ui: &mut egui::Ui, id: egui::Id, kind: IconKind) -> bool {
    let p = ui.pixels_per_point();
    let (rect, _alloc) = ui.allocate_exact_size(egui::vec2(42.0 * p, 28.0 * p), Sense::hover());
    // Interaction enregistrée explicitement : le painter custom ne sait pas dessiner
    // lui-même ses états, on leur prête ceux du widget.
    let response = ui.interact(rect, id, Sense::click());

    let is_close = matches!(kind, IconKind::Close);
    if response.hovered() {
        let bg = if is_close { CLOSE_HOVER_BG } else { P2 };
        ui.painter_at(rect)
            .rect_filled(rect, CornerRadius::same(7), bg);
    }

    // Icône : faint au repos (tous boutons), rosée au survol du close, text ailleurs.
    let icon_color = if !response.hovered() {
        FAINT
    } else if is_close {
        CLOSE_HOVER_TEXT
    } else {
        TEXT
    };

    // Le comp dessine un viewBox 12×12 dans une boîte de 11 px : échelle rendue = 11/12.
    let icon_scale = p * 11.0 / 12.0;
    draw_window_icon(&ui.painter(), rect.center(), kind, icon_color, icon_scale);
    response.clicked()
}

/// Icônes filaires du comp (viewBox 12×12, stroke-width 1.4), tracées en points logiques.
fn draw_window_icon(
    painter: &egui::Painter,
    center: egui::Pos2,
    kind: IconKind,
    color: Color32,
    p: f32,
) {
    let stroke = Stroke::new(1.4 * p, color);
    match kind {
        // Minimize : trait horizontal (comp `<line x1=2 y1=6 x2=10 y2=6/>`).
        IconKind::Minimize => {
            painter.line_segment(
                [center + egui::vec2(-4.0 * p, 0.0), center + egui::vec2(4.0 * p, 0.0)],
                stroke,
            );
        }
        // Maximize : carré arrondi (comp `<rect x=2.5 y=2.5 width=7 height=7 rx=1.5/>`).
        IconKind::Maximize => {
            painter.rect_stroke(
                egui::Rect::from_center_size(center, egui::vec2(7.0 * p, 7.0 * p)),
                CornerRadius::same((1.5 * p).round() as u8),
                stroke,
                egui::StrokeKind::Middle,
            );
        }
        // Close : croix (comp `<line x1=3 y1=3 x2=9 y2=9/>` × 2).
        IconKind::Close => {
            let d = 3.0 * p;
            painter.line_segment(
                [center - egui::vec2(d, d), center + egui::vec2(d, d)],
                stroke,
            );
            painter.line_segment(
                [center + egui::vec2(-d, d), center + egui::vec2(d, -d)],
                stroke,
            );
        }
    }
}
