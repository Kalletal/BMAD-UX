//! Plan « dégradés conformes mockup » (2026-12-28) — module de peinture partagé : dégradés
//! linéaires/radiaux PROCEDURAUX en textures `ColorImage` avec masque arrondi cuit dans l'alpha.
//!
//! Pourquoi des textures procédurales et pas des meshes (Design Notes du plan) : le mesh
//! 4 sommets (barre de budget chat — le SEUL dégradé mesh du repo, conforme, intouchable) ne
//! gère que les rectangles nets — or la plupart des cibles du comp `dashboard-native.html` sont
//! arrondies/pilules/cercles (mark, chips, bulles, switch, pastilles). Une `ColorImage` avec
//! masque arrondi couvre linéaire + radial + coins en un seul idiome ; egui 0.31 n'expose
//! AUCUNE primitive dégradé (vérifié dans la source vendue) et `load_texture` ne déduplique pas
//! → cache explicite dans `ctx.data_mut` (Memory persistant entre frames — `insert_temp` survit
//! aux frames, c'est le même idiome que l'état de drag titlebar de main.rs).
//!
//! Sémantique CSS respectée (matrice GRAD-1..4) :
//! - angles au degs CSS : 0deg = bas→haut, 90deg = G→D, 180deg = H→B (sens de `linear-gradient`) ;
//! - stops interpolés canal par canal en espace PREMULTIPLIÉ : les canaux stockés de `Color32`
//!   sont déjà premultipliés (`.r()/.g()/.b()` = rgb × alpha) — on lerp les canaux STOCKÉS et on
//!   range sans re-multiplication (sémantique CSS/navigateur) ; au-delà du dernier stop : tenue ;
//! - radial : distance normalisée par les rayons `rx`/`ry` (ellipse CSS `radial-gradient(WxH)`),
//!   `rx == ry == 0` ⇒ cercle bounding (demi-côté) — le « transparent » des comps est passé par
//!   les appelants comme MÊME rgb, alpha 0 (interpolation premultiplied du navigateur préservée).
//!
//! Toute couleur peinte ici vient de DESIGN.md ou d'une valeur codée du comp, CITÉE aux call
//! sites (règle mockups AGENTS.md).

use std::collections::HashMap;

use egui::{Color32, Context, Id, Painter, Rect, TextureHandle};

/// Blanc neutre passe-partout : la `teinte` multiplicatrice de `Painter::image` (alpha compris)
/// est le SEUL chemin de fondu — les dégradés sont peints avec leurs propres alphas codés.
pub const BLANC: Color32 = Color32::from_rgb(255, 255, 255);

/// Cap de résolution texture pour les grands halos (upside GPU assumé sur contenu doux —
/// Design Notes du plan : « cap ~512 px pour les halos »).
const CAP_TEXTURE: f32 = 512.0;

// --- Échantillonnage PUR (testable sans egui, matrice GRAD-1..4) --------------------------------

/// Dégradé linéaire 2 couleurs, sémantique CSS (GRAD-1/GRAD-2) : `angle_deg` en degs CSS
/// (0deg bas→haut, 90deg G→D, 180deg H→B, 135deg haut-gauche→bas-droit). Renvoie `w*h` pixels
/// row-major. Échantillonnuage au CENTRE de chaque pixel (coord CSS exacte).
pub fn echantillon_lineaire(w: usize, h: usize, angle_deg: f32, from: Color32, to: Color32) -> Vec<Color32> {
    echantillon_lineaire_stops(w, h, angle_deg, &[(0.0, from), (1.0, to)])
}

/// Dégradé linéaire multi-stops (bande shimmer, `.regweb`, halos à fade intermédiaire).
pub fn echantillon_lineaire_stops(w: usize, h: usize, angle_deg: f32, stops: &[(f32, Color32)]) -> Vec<Color32> {
    let (w, h) = (w.max(1), h.max(1));
    // Direction CSS du dégradé, coordonnées écran (x droite, y BAS) : d = (sin a, −cos a).
    let a = angle_deg.to_radians();
    let (dx, dy) = (a.sin(), -a.cos());
    // Longueur de la projection du rectangle sur la direction — normalisation exacte CSS.
    let l = w as f32 * dx.abs() + h as f32 * dy.abs();
    let cx = w as f32 / 2.0;
    let cy = h as f32 / 2.0;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let vx = x as f32 + 0.5 - cx;
            let vy = y as f32 + 0.5 - cy;
            let t = ((vx * dx + vy * dy) / l + 0.5).clamp(0.0, 1.0);
            pixels.push(couleur_stops(stops, t));
        }
    }
    pixels
}

/// Dégradé radial elliptique (GRAD-3) : centre relatif `(cx_rel, cy_rel)` (fraction du rect),
/// rayons `rx`/`ry` en PIXELS de la texture (`0, 0` ⇒ cercle bounding demi-côté). `t` = distance
/// normalisée ; stops en fraction de `t` ; au-delà du dernier stop : tenue de sa couleur.
pub fn echantillon_radial(
    w: usize,
    h: usize,
    cx_rel: f32,
    cy_rel: f32,
    rx: f32,
    ry: f32,
    stops: &[(f32, Color32)],
) -> Vec<Color32> {
    let (w, h) = (w.max(1), h.max(1));
    let (rx, ry) = if rx <= 0.0 && ry <= 0.0 {
        (w as f32 / 2.0, h as f32 / 2.0)
    } else {
        (rx.max(0.5), ry.max(0.5))
    };
    let cx = cx_rel * w as f32;
    let cy = cy_rel * h as f32;
    let mut pixels = Vec::with_capacity(w * h);
    for y in 0..h {
        for x in 0..w {
            let nx = (x as f32 + 0.5 - cx) / rx;
            let ny = (y as f32 + 0.5 - cy) / ry;
            let t = (nx * nx + ny * ny).sqrt();
            pixels.push(couleur_stops(stops, t));
        }
    }
    pixels
}

/// Interpolation linéaire des stops (espace PREMULTIPLIÉ, canal par canal — voir [`melange`]) ;
/// `t` hors bornes : clamp sur le premier/dernier stop.
fn couleur_stops(stops: &[(f32, Color32)], t: f32) -> Color32 {
    debug_assert!(!stops.is_empty());
    if t <= stops[0].0 {
        return stops[0].1;
    }
    for fenetre in stops.windows(2) {
        let (p0, c0) = fenetre[0];
        let (p1, c1) = fenetre[1];
        if t <= p1 {
            let u = if p1 > p0 { (t - p0) / (p1 - p0) } else { 1.0 };
            return melange(c0, c1, u);
        }
    }
    *stops.last().map(|(_, c)| c).unwrap_or(&stops[0].1)
}

/// Mélange linéaire en espace PREMULTIPLIÉ (review #1) : `.r()/.g()/.b()` renvoient les canaux
/// STOCKÉS déjà premultipliés — on lerp ces canaux et on range via `from_rgba_premultiplied`
/// SANS re-multiplication (la double premultiplication écrasait tout stop alpha < 255).
fn melange(a: Color32, b: Color32, u: f32) -> Color32 {
    let m = |x: u8, y: u8| (x as f32 + (y as f32 - x as f32) * u).round() as u8;
    Color32::from_rgba_premultiplied(m(a.r(), b.r()), m(a.g(), b.g()), m(a.b(), b.b()), m(a.a(), b.a()))
}

/// Masque arrondi cuit dans l'alpha (GRAD-4) : `rayon` en pixels texture ; antialiased sur ~1 px
/// (SDF rounded-rect). Le coverage MULTIPLIE LES 4 CANAUX STOCKÉS (premultipliés — review #1 :
/// un pixel translucide à coverage 0,5 vaut la moitié de son rgb ET de son alpha, comme le
/// blending GPU). `rayon <= 0` ⇒ coins francs (no-op) ; pilules valides (`rayon = h/2`) ;
/// cercles via `rayon = min(w,h)/2`.
pub fn masque_arrondi(pixels: &mut [Color32], w: usize, h: usize, rayon: f32) {
    if rayon <= 0.0 {
        return;
    }
    let (w, h) = (w as f32, h as f32);
    let r = rayon.min(w / 2.0).min(h / 2.0);
    let hx = w / 2.0 - r;
    let hy = h / 2.0 - r;
    for y in 0..h as usize {
        for x in 0..w as usize {
            let qx = ((x as f32 + 0.5) - w / 2.0).abs() - hx;
            let qy = ((y as f32 + 0.5) - h / 2.0).abs() - hy;
            let dx = qx.max(0.0);
            let dy = qy.max(0.0);
            let d = dx.hypot(dy) + qx.max(qy).min(0.0) - r;
            let facteur = (0.5 - d).clamp(0.0, 1.0); // AA ~1 px sur le bord.
            if let Some(c) = pixels.get_mut(y * w as usize + x) {
                let f = |v: u8| (v as f32 * facteur).round() as u8;
                *c = Color32::from_rgba_premultiplied(f(c.r()), f(c.g()), f(c.b()), f(c.a()));
            }
        }
    }
}

/// Teinte multiplicatrice de la page (GRAD-6) : blanche opaque teintée de l'alpha de page —
/// passée en `tint` à `Painter::image`, elle MULTIPLIE alpha et rgb des pixels du dégradé, donc
/// le dégradé se fonde avec la page exactement comme un `rect_filled` teinte le faisait avant.
pub fn teinte_page(alpha_page: f32) -> Color32 {
    Color32::from_rgba_unmultiplied(255, 255, 255, (alpha_page.clamp(0.0, 1.0) * 255.0).round() as u8)
}

/// `filter: brightness(f)` du comp appliqué aux STOPS d'un dégradé primary (`.btn-primary:hover`
/// `{filter:brightness(1.08)}`) : canaux × facteur, clampés 255, alpha conservé. Pur. Opère en
/// rgba NON multiplié (`Color32` stocke le premultiplié — lire les canaux bruts sinon fausserait
/// les teintes à alpha < 255).
pub fn eclaircir(couleur: Color32, facteur: f32) -> Color32 {
    let [r, g, b, a] = couleur.to_srgba_unmultiplied();
    let f = |v: u8| ((v as f32 * facteur).round().clamp(0.0, 255.0)) as u8;
    Color32::from_rgba_unmultiplied(f(r), f(g), f(b), a)
}

// --- Peinture avec cache frame-persistant (GRAD-5) -----------------------------------------------

/// Cache des textures de dégradé — vit dans le `Memory` d'egui via `insert_temp` (persistant
/// entre frames, idioome déjà utilisé pour le drag titlebar ; « temp » = jamais sérialisé sur
/// disque, JAMAIS effacé entre frames).
#[derive(Clone, Default)]
struct CacheDegrades {
    entries: HashMap<String, TextureHandle>,
}

fn id_cache() -> Id {
    Id::new("bmad_degrade_cache")
}

/// Texture mémoïsée : même clé (kind+taille+couleurs+rayon) ⇒ MÊME `TextureHandle` réutilisé,
/// aucune réallocation par frame (GRAD-5) ; clé divergente ⇒ nouvelle entrée, jamais
/// d'écriture dans un handle partagé.
///
/// Accès EN PLACE au `Memory` (review #5) : sur hit, seul le HANDLE est cloné — jamais la table
/// (l'ancien `get_temp(...).unwrap_or_default()` clonait tout le HashMap, clés String + handles,
/// à chaque peinture, ~15 sites/frame) ; sur miss, insertion en place via `get_temp_mut_or_default`.
fn texture(ctx: &Context, cle: String, w: usize, h: usize, pixels: Vec<Color32>) -> TextureHandle {
    if let Some(existant) = ctx.data_mut(|d| d.get_temp_mut_or_default::<CacheDegrades>(id_cache()).entries.get(&cle).cloned()) {
        return existant;
    }
    let image = egui::ColorImage {
        size: [w, h],
        pixels,
    };
    let handle = ctx.load_texture(format!("degrade:{cle}"), image, egui::TextureOptions::LINEAR);
    ctx.data_mut(|d| d.get_temp_mut_or_default::<CacheDegrades>(id_cache()).entries.insert(cle, handle.clone()));
    handle
}

/// Quantification des dimensions texture pour borner la croissance du cache (review #2) : pas de
/// 64 texels AU-DELÀ de 128 texels ; en dessous, dimensions EXACTES. Tous les grands rects peints
/// ici sont des surfaces DOUCES (halos, glow hero, fond `.main`, halo de table) où le plan admit
/// déjà l'upscale GPU — quantifier rend les clés STABLES sous resize/fenêtre/press-scale (le fond
/// `.main` changeait de th tous les ~2,5 px de hauteur → des centaines d'entrées par drag-resize)
/// SANS éviction : egui libère une texture dès que le dernier `TextureHandle` tombe (`Drop` →
/// `free`), or un mesh en vol ne référence la texture que par ID — toute éviction mid-frame
/// pourrait la supprimer sous un mesh déjà tessellé. La quantification ne supprime JAMAIS rien.
const PAS_QUANTIF: f32 = 64.0;
const SEUIL_QUANTIF: f32 = 128.0;

fn quantifier_tex(v: f32) -> f32 {
    if v <= SEUIL_QUANTIF {
        v
    } else {
        (v / PAS_QUANTIF).round() * PAS_QUANTIF
    }
}

/// Résolution texture du rect destination : size en points, bornée au CAP (halos) — le sampling
/// est relatif, l'upside GPU est assumé sur contenu doux. Dimensions quantifiées en pas grossiers
/// au-delà de 128 texels (review #2, voir [`quantifier_tex`]). Renvoie (tw, th, facteur d'échelle).
fn resolution(rect: Rect) -> (usize, usize, f32) {
    let w = rect.width().max(1.0);
    let h = rect.height().max(1.0);
    let ech = (CAP_TEXTURE / w.max(h)).min(1.0);
    (
        quantifier_tex((w * ech).round()).max(1.0) as usize,
        quantifier_tex((h * ech).round()).max(1.0) as usize,
        ech,
    )
}

/// Peint des pixels de dégradé dans `rect` : masque arrondi cuit + texture cachée + teinte
/// multiplicatrice (GRAD-6). Commun aux variantes linéaire et multi-stops.
fn peindre_pixels(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    cle: String,
    mut pixels: Vec<Color32>,
    tw: usize,
    th: usize,
    rayon_tex: f32,
    teinte: Color32,
) {
    masque_arrondi(&mut pixels, tw, th, rayon_tex);
    let handle = texture(ctx, cle, tw, th, pixels);
    painter.image(handle.id(), rect, Rect::from_min_max(egui::pos2(0.0, 0.0), egui::pos2(1.0, 1.0)), teinte);
}

/// Peint un dégradé linéaire multi-stops dans `rect` : texture cachée + masque arrondi `rayon_px`
/// (points destination) + teinte multiplicatrice (GRAD-6). Kind de clé « L ».
#[allow(clippy::too_many_arguments)]
pub fn peindre_lineaire_stops(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    angle_deg: f32,
    stops: &[(f32, Color32)],
    rayon_px: f32,
    teinte: Color32,
) {
    if rect.width() < 0.5 || rect.height() < 0.5 || stops.is_empty() {
        return;
    }
    let (tw, th, ech) = resolution(rect);
    let rayon_tex = quantifier_tex(rayon_px * ech);
    let cle = format!(
        "L|{tw}x{th}|{angle_deg:.2}|{}|{rayon_tex:.1}",
        stops.iter().map(|(p, c)| format!("{p:.3}{c:?}")).collect::<String>()
    );
    let pixels = echantillon_lineaire_stops(tw, th, angle_deg, stops);
    peindre_pixels(ctx, painter, rect, cle, pixels, tw, th, rayon_tex, teinte);
}

/// Dégradé linéaire 2 couleurs (idiome le plus courant des sites du plan) — échantillonné par
/// [`echantillon_lineaire`] pur.
pub fn peindre_lineaire(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    angle_deg: f32,
    from: Color32,
    to: Color32,
    rayon_px: f32,
    teinte: Color32,
) {
    if rect.width() < 0.5 || rect.height() < 0.5 {
        return;
    }
    let (tw, th, ech) = resolution(rect);
    let rayon_tex = quantifier_tex(rayon_px * ech);
    // Clé identique à `peindre_lineaire_stops` pour le même dégradé 2 stops (même entrée de cache,
    // pinné par test).
    let cle = format!(
        "L|{tw}x{th}|{angle_deg:.2}|{}|{rayon_tex:.1}",
        format!("{:.3}{from:?}{:.3}{to:?}", 0.0, 1.0)
    );
    let pixels = echantillon_lineaire(tw, th, angle_deg, from, to);
    peindre_pixels(ctx, painter, rect, cle, pixels, tw, th, rayon_tex, teinte);
}

/// Dégradé radial elliptique (halos D2, glow hero, hub, fond `.main`). Kind de clé « R ».
#[allow(clippy::too_many_arguments)]
pub fn peindre_radial(
    ctx: &Context,
    painter: &Painter,
    rect: Rect,
    cx_rel: f32,
    cy_rel: f32,
    rx_px: f32,
    ry_px: f32,
    stops: &[(f32, Color32)],
    rayon_px: f32,
    teinte: Color32,
) {
    if rect.width() < 0.5 || rect.height() < 0.5 || stops.is_empty() {
        return;
    }
    let (tw, th, ech) = resolution(rect);
    // Rayons/rayon en texels QUANTIFÉS (review #2) : mêmes pas grossiers que tw/th, sinon les
    // clés radiales continueraient de diverger à chaque pixel de resize (rx = rx_px × ech).
    let rayon_tex = quantifier_tex(rayon_px * ech);
    let rx_tex = quantifier_tex(rx_px * ech);
    let ry_tex = quantifier_tex(ry_px * ech);
    let cle = format!(
        "R|{tw}x{th}|{cx_rel:.3}|{cy_rel:.3}|{rx_tex:.1}|{ry_tex:.1}|{}|{rayon_tex:.1}",
        stops.iter().map(|(p, c)| format!("{p:.3}{c:?}")).collect::<String>()
    );
    let pixels = echantillon_radial(tw, th, cx_rel, cy_rel, rx_tex, ry_tex, stops);
    // Même helper partagé que `peindre_lineaire` (review #9) : masque + texture cachée + image,
    // comportement strictement identique à l'inline précédent.
    peindre_pixels(ctx, painter, rect, cle, pixels, tw, th, rayon_tex, teinte);
}

// --- Tests (matrice GRAD-1..6 du plan) -------------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    const A: Color32 = Color32::from_rgb(0x10, 0x20, 0x30);
    const B: Color32 = Color32::from_rgb(0x90, 0xA0, 0xB0);

    fn px(pixels: &[Color32], w: usize, x: usize, y: usize) -> Color32 {
        pixels[y * w + x]
    }

    /// Écart maximal par canal (rgba non multiplié) — tolérance des assertions d'interpolation.
    fn ecart(a: Color32, b: Color32) -> f32 {
        let d = |x: u8, y: u8| (x as f32 - y as f32).abs();
        d(a.r(), b.r()).max(d(a.g(), b.g())).max(d(a.b(), b.b())).max(d(a.a(), b.a()))
    }

    /// GRAD-1 — linéaire 135° : coin haut-gauche = deep, bas-droit = glow, milieu = interpolation.
    #[test]
    fn grad1_lineaire_135() {
        let (w, h) = (9, 9); // dimension IMPAIR : le pixel central tombe exactement sur t = 0,5.
        let deep = Color32::from_rgb(0x3d, 0x7f, 0xe8);
        let glow = Color32::from_rgb(0x6e, 0xd4, 0xf5);
        let p = echantillon_lineaire(w, h, 135.0, deep, glow);
        let tg = px(&p, w, 0, 0);
        let td = px(&p, w, 8, 8);
        let tm = px(&p, w, 4, 4);
        assert!(ecart(tg, deep) < 6.0, "coin haut-gauche ≈ deep ({tg:?} vs {deep:?})");
        assert!(ecart(td, glow) < 6.0, "coin bas-droit ≈ glow ({td:?} vs {glow:?})");
        let attendu = melange(deep, glow, 0.5);
        assert!(ecart(tm, attendu) < 2.0, "milieu = interpolation linéaire ({tm:?} vs {attendu:?})");
    }

    /// GRAD-2 — 90deg = G→D puis 180deg = H→B exacts (sémantique CSS), aux centres de pixels.
    #[test]
    fn grad2_lineaire_90_180() {
        let (w, h) = (9, 5);
        let p90 = echantillon_lineaire(w, h, 90.0, A, B);
        // Colonne gauche : t constant par ligne = 0,5/w ; colonne droite : 1 − 0,5/w.
        let t_gauche = 0.5 / w as f32;
        for y in 0..h {
            let attendu = melange(A, B, t_gauche);
            assert!(ecart(px(&p90, w, 0, y), attendu) < 1.5, "90deg ligne {y} gauche");
            let attendu = melange(A, B, 1.0 - t_gauche);
            assert!(ecart(px(&p90, w, w - 1, y), attendu) < 1.5, "90deg ligne {y} droite");
        }
        let p180 = echantillon_lineaire(w, h, 180.0, A, B);
        let t_haut = 0.5 / h as f32;
        for x in 0..w {
            let attendu = melange(A, B, t_haut);
            assert!(ecart(px(&p180, w, x, 0), attendu) < 1.5, "180deg colonne {x} haut");
            let attendu = melange(A, B, 1.0 - t_haut);
            assert!(ecart(px(&p180, w, x, h - 1), attendu) < 1.5, "180deg colonne {x} bas");
        }
        // Monotonie le long de l'axe 90deg.
        let rouge: Vec<u8> = (0..w).map(|x| px(&p90, w, x, 2).r()).collect();
        for fenetre in rouge.windows(2) {
            assert!(fenetre[1] >= fenetre[0], "90deg monotone G→D");
        }
    }

    /// GRAD-3 — radial : centre = stop0, bord = transparent, décroissance monotone.
    #[test]
    fn grad3_radial() {
        let (w, h) = (21, 21);
        let centre = Color32::from_rgba_unmultiplied(0x6e, 0xd4, 0xf5, 33); // glow hero .13
        let transparent = Color32::from_rgba_unmultiplied(0x6e, 0xd4, 0xf5, 0);
        let p = echantillon_radial(w, h, 0.5, 0.5, 0.0, 0.0, &[(0.0, centre), (0.65, transparent), (1.0, transparent)]);
        assert_eq!(px(&p, w, 10, 10), centre, "centre = stop0");
        assert_eq!(px(&p, w, 0, 10).a(), 0, "bord = transparent");
        // Décroissance monotone de l'alpha le long du rayon horizontal droit.
        let mut precedent = 255u8;
        for x in 10..21 {
            let a = px(&p, w, x, 10).a();
            assert!(a <= precedent, "alpha décroissant depuis le centre (x={x})");
            precedent = a;
        }
    }

    /// GRAD-4 — masque arrondi : coins alpha 0, corps opaque ; pilules (rayon = h/2) valides.
    #[test]
    fn grad4_masque_arrondi() {
        let (w, h) = (8, 8);
        let mut pixels = vec![Color32::from_rgba_unmultiplied(200, 100, 50, 255); w * h];
        masque_arrondi(&mut pixels, w, h, 3.0);
        assert_eq!(px(&pixels, w, 0, 0).a(), 0, "coin haut-gauche vide");
        assert_eq!(px(&pixels, w, 7, 7).a(), 0, "coin bas-droit vide");
        assert_eq!(px(&pixels, w, 4, 4).a(), 255, "corps opaque");
        // Pilule 14×3 (pastille rail) : rayon = h/2 — géométrie STADE du comp : le coin de la
        // boîte englobe déjà une partie du demi-cercle terminal (SDF exact : coverage partielle,
        // jamais un trou), le corps est opaque.
        let (w2, h2) = (14, 3);
        let mut pilule = vec![Color32::from_rgba_unmultiplied(10, 20, 30, 255); w2 * h2];
        masque_arrondi(&mut pilule, w2, h2, h2 as f32 / 2.0);
        let coin = px(&pilule, w2, 0, 0).a();
        assert!(coin > 0 && coin < 255, "pilule : coin à coverage partiel (AA du demi-cercle), got {coin}");
        assert_eq!(px(&pilule, w2, 0, 1).a(), 255, "pilule : extrémité gauche opaque");
        assert_eq!(px(&pilule, w2, 7, 1).a(), 255, "pilule : corps opaque");
    }

    /// GRAD-5 — cache : même clé ⇒ MÊME TextureHandle ; clé divergente ⇒ nouvelle entrée.
    #[test]
    fn grad5_cache() {
        let ctx = Context::default();
        let pixels = echantillon_lineaire(4, 2, 90.0, A, B);
        let h1 = texture(&ctx, "K|cle".to_owned(), 4, 2, pixels.clone());
        let h2 = texture(&ctx, "K|cle".to_owned(), 4, 2, pixels);
        assert_eq!(h1.id(), h2.id(), "même clé ⇒ même handle, pas de réallocation");
        let h3 = texture(&ctx, "K|cle-divergente".to_owned(), 4, 2, echantillon_lineaire(4, 2, 180.0, A, B));
        assert_ne!(h1.id(), h3.id(), "clé divergente ⇒ nouvelle entrée");
    }

    /// GRAD-6 — teinte alpha de page : teinte blanche multiplicatrice, alpha de pageexact.
    #[test]
    fn grad6_tint_alpha() {
        let t = teinte_page(0.5);
        let [r, g, b, a] = t.to_srgba_unmultiplied(); // lecture en rgba NON multiplié (stockage premultiplié).
        assert_eq!((r, g, b), (255, 255, 255), "teinte blanche (rgb neutre)");
        assert_eq!(a, 128, "alpha = alpha de page × 255");
        assert_eq!(teinte_page(0.0).a(), 0);
        assert_eq!(teinte_page(1.0).a(), 255);
        // Le tint multiplie : pixel .28 × page .5 ⇒ ~36/255 ≈ .14 effective.
        let pixel = Color32::from_rgba_unmultiplied(61, 127, 232, 71);
        let teinte = teinte_page(0.5);
        let effectif = (pixel.a() as f32 * teinte.a() as f32 / 255.0).round() as u8;
        assert_eq!(effectif, 36);
    }

    /// `eclaircir` = brightness du comp : canaux × facteur clampés, alpha conservé. Lecture en
    /// rgba NON multiplié avec tolérance ±2 : le couple premultiplié↔non-multiplié d'egui
    /// double-roundit les canaux (probe 2026-12-28 : ±1 constaté à alpha 200).
    #[test]
    fn eclaircir_brightness() {
        let deep = Color32::from_rgba_unmultiplied(0x3d, 0x7f, 0xe8, 200);
        let c = eclaircir(deep, 1.08);
        let [r, g, b, a] = c.to_srgba_unmultiplied();
        assert!(
            (r as i32 - 0x42).abs() <= 2 && (g as i32 - 0x89).abs() <= 2 && (b as i32 - 0xfb).abs() <= 2,
            "canaux ×1.08 clampés ({r},{g},{b})"
        );
        assert_eq!(a, 200, "alpha conservé");
        let blanc = eclaircir(Color32::from_rgb(250, 250, 250), 1.08);
        assert_eq!(blanc.to_srgba_unmultiplied(), [255, 255, 255, 255], "clamp 255");
    }
    /// Review #1 — interpolation translucide en espace PREMULTIPLIÉ : deux stops MÊME rgb, alpha
    /// décroissant → le canal stocké doit être LINÉAIRE entre les canaux premultipliés des deux
    /// stops, SANS re-multiplication (la double premultiplication écrasait r vers le bas au lieu
    /// du lerp attendu). Cas `.regweb`/glows/bulles : fade alpha < 255 sur rgb constant.
    #[test]
    fn melange_translucide_premultiplie() {
        let a = Color32::from_rgba_unmultiplied(200, 100, 50, 200); // stop translucide
        let b = Color32::from_rgba_unmultiplied(200, 100, 50, 100); // même rgb, alpha moitié moins
        let (ra, rb) = (a.r() as f32, b.r() as f32);
        assert!(ra > rb && rb > 0.0, "canaux stockés premultipliés distincts ({ra}, {rb})");
        for i in 0..=10 {
            let u = i as f32 / 10.0;
            let m = melange(a, b, u);
            let attendu = ra + (rb - ra) * u;
            assert!((m.r() as f32 - attendu).abs() <= 1.0, "r premultiplié linéaire en u={u} (got {}, attendu {attendu})", m.r());
            let attendue_a = (200.0 + (100.0 - 200.0) * u).round() as u8;
            assert_eq!(m.a(), attendue_a, "alpha lerpé en u={u}");
        }
        // Pas de double premultiplication : le buggy `from_rgba_unmultiplied` sur canaux déjà
        // premultipliés re-multiplie le lerp par alpha/255 — bien en dessous de la valeur stockée.
        let milieu = melange(a, b, 0.5);
        let double = Color32::from_rgba_unmultiplied(milieu.r(), milieu.g(), milieu.b(), milieu.a()).r();
        assert!(double + 2 < milieu.r(), "le stocké n'est PAS re-multiplié ({double} vs {})", milieu.r());
        // Masque : le coverage multiplie les 4 canaux stockés (pas seulement l'alpha).
        let base = Color32::from_rgba_unmultiplied(90, 162, 255, 128);
        let (w, h) = (8, 8);
        let mut pixels = vec![base; w * h];
        masque_arrondi(&mut pixels, w, h, 3.0);
        let coin = px(&pixels, w, 0, 0);
        assert_eq!(coin.a(), 0, "coin vide");
        let bord = px(&pixels, w, 0, 1); // coverage partiel (SDF du coin arrondi)
        if bord.a() > 0 && bord.a() < 128 {
            let f = bord.a() as f32 / 128.0;
            assert!((bord.r() as f32 - base.r() as f32 * f).abs() <= 1.5, "rgb du bord scalé par le coverage ({bord:?})");
        }
    }

    /// Review #10 — `peindre_lineaire` et `peindre_lineaire_stops` doivent produire la MÊME clé
    /// de cache pour le même dégradé 2 stops (le commentaire de `peindre_lineaire` le promet :
    /// une seule entrée de cache après les deux appels — sinon dérive silencieuse en duplicates).
    #[test]
    fn peindre_lineaire_meme_cle_que_stops() {
        let ctx = Context::default();
        let rect = Rect::from_min_size(egui::pos2(4.0, 4.0), egui::vec2(40.0, 12.0));
        let painter = Painter::new(ctx.clone(), egui::LayerId::new(egui::Order::Background, Id::new("test_cle")), rect.expand(8.0));
        peindre_lineaire(&ctx, &painter, rect, 90.0, A, B, 3.0, BLANC);
        peindre_lineaire_stops(&ctx, &painter, rect, 90.0, &[(0.0, A), (1.0, B)], 3.0, BLANC);
        let nb = ctx.data(|d| d.get_temp::<CacheDegrades>(id_cache()).map(|c| c.entries.len()));
        assert_eq!(nb, Some(1), "même dégradé 2 stops ⇒ UNE entrée de cache (clés identiques)");
    }
}
