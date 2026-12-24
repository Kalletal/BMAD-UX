//! E10-REQ-01/02 (epic surfaces P4, story « markdown rendu et cliquable ») — parseur markdown
//! PUR d'un sous-ensemble CONTRACTÉ, partagé par l'aperçu Documents et les bulles assistant :
//! titres h1-h6, graisse/italique, puces + numérotées, citation, ligne horizontale, code inline
//! et blocs de code, liens `[label](cible)`, tables simples.
//!
//! Discipline du repo : sémantique PURE testable sans egui (idiome `documents_view`/`reglages`),
//! zéro dépendance neuve (precedent zéro-dépendance du parseur). La peinture vit dans
//! `crate::md_peinture` ; la résolution des cibles de liens (projet / hors projet / externe /
//! ancre) vit ici — jamais devinée, jamais d'app externe lancée (contrat V2 [ADOPTED]).
//!
//! **Queue brute** : `separer_rendable` coupe le texte à la première structure inachevée (fence
//! non fermé, inline inachevé, structure coupée) — la queue part en texte brut VERBATIM (jamais
//! de marqueurs parasites `**`, `](` une frame, contrat E10-REQ-02). Le rendu est une
//! présentation ; la source reste le ledger / le disque.

use std::path::{Path, PathBuf};

// --- Segments inline et blocs ----------------------------------------------------------------------

/// Un segment inline : texte plat + flags de mise en forme. `lien = Some(cible)` porte la cible
/// BRUTE du lien markdown (résolution au clic — [`resoudre_lien`]) ; un label enrichi produit
/// plusieurs segments partageant la même cible.
#[derive(Debug, Clone, PartialEq)]
pub struct Sg {
    pub texte: String,
    pub gras: bool,
    pub italique: bool,
    pub mono: bool,
    pub lien: Option<String>,
}

impl Sg {
    fn plat(texte: impl Into<String>, gras: bool, italique: bool) -> Self {
        Self { texte: texte.into(), gras, italique, mono: false, lien: None }
    }
}

/// Un bloc du sous-ensemble contracté.
#[derive(Debug, Clone, PartialEq)]
pub enum BlocMd {
    /// Titre `#`…`######` (niveau 1-6).
    Titre { niveau: u8, segments: Vec<Sg> },
    /// Paragraphe — lignes continues jointes (sémantique markdown), rendu avec retour à la ligne.
    Paragraphe(Vec<Sg>),
    /// Liste à puces OU numérotée — un item par ligne source ; `marqueur` = « - » ou « 1. » etc.
    Liste { ordee: bool, items: Vec<(String, Vec<Sg>)> },
    /// Citation — une ligne inline par ligne source `>`.
    Citation(Vec<Vec<Sg>>),
    /// Ligne horizontale (`---`, `***`, `___`).
    LigneHorizontale,
    /// Bloc de code clôturé par ``` — code TEL QUE LU (aucun inline parsé dedans).
    CodeBloc { code: String },
    /// Table simple : cellules parsées (`lignes`) + lignes SOURCES (`brutes`) — le repli « table
    /// trop large → texte brut tel que lu » rejoue `brutes` mot pour mot (jamais de tableau cassé).
    Table { lignes: Vec<Vec<Vec<Sg>>>, brutes: Vec<String> },
}

/// Document rendu : blocs du préfixe rendable + queue brute telle que lue.
#[derive(Debug, Clone, PartialEq)]
pub struct DocMd {
    pub blocs: Vec<BlocMd>,
    pub brut_queue: String,
}

// --- Séparation rendable / queue brute (E10-REQ-02 « jamais de marqueurs parasites ») --------------

/// Coupe le texte en (préfixe RENDABLE, queue BRUTE). La queue porte toute structure inachevée :
/// fence non fermé, inline inachevé (`**` orphelin, backtick orphelin, `[label](` sans cible),
/// structure coupée (troncature au plafond 256 KiB). Le prefixe se parse ; la queue s'affiche
/// telle que lue jusqu'à complétion, puis se rend.
pub fn separer_rendable(texte: &str) -> (String, String) {
    let coupe = borne_fin_rendable(texte);
    let (avant, apres) = texte.split_at(coupe);
    (avant.to_owned(), apres.to_owned())
}

/// Document complet : sépare puis parse le préfixe rendable.
pub fn parse(texte: &str) -> DocMd {
    let (rendable, queue) = separer_rendable(texte);
    DocMd { blocs: blocs_de(&rendable), brut_queue: queue }
}

/// Borne (en octets) du préfixe rendable : début de la première structure inachevée, ou `len`.
fn borne_fin_rendable(texte: &str) -> usize {
    // 0) Les lignes qui sont une RÈGLE HORIZONTALE (`---`, `***`, `___`) ne sont jamais de
    // l'emphase — masquées (espaces, MÊME longueur en octets) pour que le détecteur inline ne
    // les mette jamais en queue (« *** » seul = hr, pas un `***` ouvert).
    let masque: String = texte
        .split_inclusive('\n')
        .map(|ligne| {
            let corps = ligne.trim_end_matches('\n');
            let fin = &ligne[corps.len()..];
            if est_ligne_horizontale(corps.trim()) {
                format!("{}{fin}", " ".repeat(corps.len()))
            } else {
                ligne.to_owned()
            }
        })
        .collect();

    // 1) Fence non fermé : tout, depuis la ligne d'OUVERTURE de la fence, est brut.
    let mut dans_fence = false;
    let mut fence_debut: Option<usize> = None;
    let mut offset_ligne = 0usize;
    for ligne in masque.split_inclusive('\n') {
        if ligne.trim_start().starts_with("```") {
            if dans_fence {
                dans_fence = false;
            } else {
                dans_fence = true;
                fence_debut = Some(offset_ligne);
            }
        }
        offset_ligne += ligne.len();
    }
    let prefixe = match fence_debut.filter(|_| dans_fence) {
        Some(debut) => &masque[..debut],
        None => masque.as_str(),
    };

    // 2) Inline inachevé dans le préfixe : coupe à la PREMIÈRE ouverture non refermée.
    // (positions identiques dans `texte` — le masquage préserve les longueurs octet par octet)
    match premiere_ouverture_inachvee(prefixe) {
        Some(pos) => pos,
        None => prefixe.len(),
    }
}

#[derive(Debug, Clone, Copy, PartialEq)]
enum Att {
    Code,
    Gras,
    Ital,
    Bracket,
}

/// Première position (octets) d'une ouverture inline jamais refermée — `None` = tout est complet.
fn premiere_ouverture_inachvee(texte: &str) -> Option<usize> {
    let chars: Vec<char> = texte.chars().collect();
    let byte_de_char: Vec<usize> = {
        let mut acc = Vec::with_capacity(chars.len() + 1);
        let mut total = 0usize;
        for c in &chars {
            acc.push(total);
            total += c.len_utf8();
        }
        acc
    };
    let mut pile: Vec<(Att, usize)> = Vec::new(); // (kind, position char)
    let mut candidat_bracket: Option<usize> = None; // « ] » vu : « (cible) » attendu juste après.
    let mut dans_cible: Option<usize> = None; // position du « [ » — cible en cours jusqu'au « ) ».

    let mut i = 0usize;
    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                i += 2; // séquence échappée : jamais un marqueur.
                continue;
            }
            '`' => {
                if pile.last().is_some_and(|(k, _)| *k == Att::Code) {
                    pile.pop();
                } else {
                    pile.push((Att::Code, i));
                }
            }
            '*' => {
                // RUN complet consommé d'un coup (`**` ≠ deux ouvertures successives) —
                // `_`/`__` ne sont PAS suivis : le sous-ensemble P4 ne les contracte pas
                // (littéraux côté inline) — les suivre couperait du texte légitime en queue.
                // Toute famille d'étoiles (`*`/`**`/`***`) referme n'importe quel opener de la
                // même famille (imbrications `**gras *ital* gras**`, `***x***`).
                let lon = chars[i..].iter().take_while(|x| **x == '*').count();
                if pile.last().is_some_and(|(k, _)| matches!(k, Att::Gras | Att::Ital)) {
                    pile.pop();
                } else {
                    pile.push((Att::Gras, i));
                }
                i += lon - 1; // le `i += 1` final achève le run.
            }
            '[' => {
                candidat_bracket = None;
                pile.push((Att::Bracket, i));
            }
            ']' => {
                if let Some(idx) = pile.iter().rposition(|(k, _)| *k == Att::Bracket) {
                    let (_, pos) = pile.remove(idx);
                    candidat_bracket = Some(pos);
                }
            }
            '(' if candidat_bracket.is_some() => {
                dans_cible = candidat_bracket.take();
            }
            _ => {
                if candidat_bracket.is_some() && !c.is_whitespace() {
                    // Autre caractère avant la cible → ce n'était pas une structure de lien.
                    candidat_bracket = None;
                }
                if dans_cible.is_some() && c == ')' {
                    dans_cible = None; // lien complet.
                }
            }
        }
        i += 1;
    }

    // Inachevé = ouverture empilée OU cible de lien ouverte en fin de texte (« [label](x »).
    let inacheve = pile.iter().map(|(_, p)| *p).chain(dans_cible).min();
    inacheve.map(|p| byte_de_char[p])
}

// --- Parseur de blocs ------------------------------------------------------------------------------

/// Parse le préfixe RENDABLE en blocs. Défensif : une fence ouverte en fin de texte devient un
/// bloc de code jusqu'à la fin (la séparation aurait déjà coupé — garde additive).
fn blocs_de(texte: &str) -> Vec<BlocMd> {
    let lignes: Vec<&str> = texte.lines().collect();
    let mut blocs: Vec<BlocMd> = Vec::new();
    let mut i = 0usize;

    while i < lignes.len() {
        let ligne = lignes[i];
        let nue = ligne.trim();

        if nue.is_empty() {
            i += 1;
            continue;
        }

        // Fence de code ``` (langage optionnel) — fermée ou jusqu'à la fin (défensif).
        if let Some(reste) = nue.strip_prefix("```") {
            let mut code = String::new();
            i += 1;
            while i < lignes.len() {
                if lignes[i].trim() == "```" {
                    i += 1;
                    break;
                }
                if !code.is_empty() {
                    code.push('\n');
                }
                code.push_str(lignes[i]);
                i += 1;
            }
            let _ = reste; // langage : non affiché en P4 (sous-ensemble contracté).
            blocs.push(BlocMd::CodeBloc { code });
            continue;
        }

        // Titre #…###### — le NIVEAU compte les dièses de `nue` elle-même (le premier `#`
        // déclenche la branche), puis le reste doit être vide ou commencer par une espace.
        if nue.starts_with('#') {
            let niveau = nue.chars().take_while(|c| *c == '#').count();
            if niveau >= 1 && niveau <= 6 {
                let reste = &nue[niveau..];
                if reste.is_empty() || reste.starts_with(' ') {
                    blocs.push(BlocMd::Titre {
                        niveau: niveau as u8,
                        segments: inline(reste.trim(), false, false),
                    });
                    i += 1;
                    continue;
                }
            }
        }

        // Ligne horizontale : ---, *** ou ___ (3+, espaces tolérés).
        if est_ligne_horizontale(nue) {
            blocs.push(BlocMd::LigneHorizontale);
            i += 1;
            continue;
        }

        // Table simple : ligne `|…|` suivie d'une ligne de délimiteur `|---|---|`.
        if nue.contains('|') && i + 1 < lignes.len() && est_delimiteur_table(lignes[i + 1].trim()) {
            let entete = cellules_de(ligne);
            let delim = lignes[i + 1].to_owned();
            i += 2; // entête + délimiteur.
            let mut rows = vec![entete.iter().map(|c| inline(c, false, false)).collect::<Vec<_>>()];
            // Les lignes SOURCES incluent la ligne de délimiteur : le repli « table trop large »
            // rejoue la table TELLE QUE LUE, délimiteur compris.
            let mut brutes = vec![ligne.to_owned(), delim];
            while i < lignes.len() && lignes[i].contains('|') && !lignes[i].trim().is_empty() {
                rows.push(cellules_de(lignes[i]).iter().map(|c| inline(c, false, false)).collect());
                brutes.push(lignes[i].to_owned());
                i += 1;
            }
            blocs.push(BlocMd::Table { lignes: rows, brutes });
            continue;
        }

        // Citation : lignes `> …` consécutives.
        if nue.starts_with('>') {
            let mut quote = Vec::new();
            while i < lignes.len() && lignes[i].trim_start().starts_with('>') {
                let contenu = lignes[i].trim_start().trim_start_matches('>').trim_start();
                quote.push(inline(contenu, false, false));
                i += 1;
            }
            blocs.push(BlocMd::Citation(quote));
            continue;
        }

        // Liste (puces `-`/`*`/`+` ou numérotée `1.`/`1)`) — un item par ligne, blocs consécutifs.
        if let Some((_, ordee, _)) = item_liste(nue) {
            let mut items: Vec<(String, Vec<Sg>)> = Vec::new();
            while i < lignes.len() {
                match item_liste(lignes[i].trim()) {
                    Some((m, _, c)) => {
                        items.push((m, inline(c, false, false)));
                        i += 1;
                    }
                    None => break,
                }
            }
            let _ = ordee; // le marqueur porte déjà la forme (« 1. » vs « - »).
            blocs.push(BlocMd::Liste { ordee, items });
            continue;
        }

        // Paragraphe : lignes continues jointes (sémantique markdown).
        let mut morceaux = vec![nue.to_owned()];
        i += 1;
        while i < lignes.len() {
            let suivante = lignes[i].trim();
            if suivante.is_empty()
                || suivante.starts_with('#')
                || suivante.starts_with('>')
                || suivante.starts_with("```")
                || est_ligne_horizontale(suivante)
                || item_liste(suivante).is_some()
                // Table qui suit sans ligne vide : le paragraphe ne l'avale pas (BH-06).
                || est_delimiteur_table(suivante)
                || (suivante.contains('|')
                    && lignes
                        .get(i + 1)
                        .map(|s| est_delimiteur_table(s.trim()))
                        .unwrap_or(false))
            {
                break;
            }
            morceaux.push(suivante.to_owned());
            i += 1;
        }
        let joint = morceaux.join(" ");
        blocs.push(BlocMd::Paragraphe(inline(&joint, false, false)));
    }

    blocs
}

/// `---` / `***` / `___` (3+ du même caractère, espaces tolérés) — mais pas un délimiteur de
/// table (celui-ci est consommé avant, dans la branche table). Pur.
fn est_ligne_horizontale(nue: &str) -> bool {
    let sans_espaces: String = nue.chars().filter(|c| !c.is_whitespace()).collect();
    let mut chars = sans_espaces.chars();
    match (chars.next(), chars.next()) {
        (Some(premier), Some(second)) => {
            premier == second && (premier == '-' || premier == '*' || premier == '_') && sans_espaces.chars().all(|c| c == premier) && sans_espaces.len() >= 3
        }
        _ => false,
    }
}

/// Ligne de délimiteur de table : uniquement `|`, `-`, `:`, espaces — avec au moins un `-`. Pur.
fn est_delimiteur_table(nue: &str) -> bool {
    !nue.is_empty()
        && nue.contains('-')
        && nue.contains('|')
        && nue.chars().all(|c| matches!(c, '|' | '-' | ':' | ' '))
}

/// Cellules d'une ligne de table : découpe sur `|`, bords vides retirés. Pur.
fn cellules_de(ligne: &str) -> Vec<String> {
    let nue = ligne.trim();
    let sans_bords = nue.strip_prefix('|').unwrap_or(nue);
    let sans_bords = sans_bords.strip_suffix('|').unwrap_or(sans_bords);
    sans_bords.split('|').map(|c| c.trim().to_owned()).collect()
}

/// Item de liste : `(marqueur, ordonnée, contenu)`. Pur.
fn item_liste(nue: &str) -> Option<(String, bool, &str)> {
    for puce in ["- ", "* ", "+ "] {
        if let Some(reste) = nue.strip_prefix(puce) {
            return Some((puce.trim().to_owned(), false, reste.trim()));
        }
    }
    // Numérotée : chiffres + « . » ou « ) » suivi d'UN ESPACE ou de la FIN (CommonMark) —
    // « 3.5 … » n'est pas un item (un chiffre après le point n'est pas un marqueur, BH-05) ;
    // la forme d'origine est conservée (« 1) » reste « 1) »).
    let fin = nue.find(|c: char| c == '.' || c == ')')?;
    let (avant, apres) = nue.split_at(fin);
    if avant.is_empty() || !avant.chars().all(|c| c.is_ascii_digit()) {
        return None;
    }
    let (delim, reste) = apres.split_at(1.min(apres.len()));
    if !reste.is_empty() && !reste.starts_with(char::is_whitespace) {
        return None;
    }
    Some((format!("{avant}{delim}"), true, reste.trim_start()))
}

// --- Parseur inline (graisse, italique, code, liens) ----------------------------------------------

/// Parse le markdown inline en segments plats. `graisse`/`italique` portent les flags HÉRITÉS
/// (imbrication `**gras *ital* gras**` supportée ; `***x***` = gras + italique). Pur.
pub fn inline(texte: &str, gras: bool, italique: bool) -> Vec<Sg> {
    let chars: Vec<char> = texte.chars().collect();
    let mut segments: Vec<Sg> = Vec::new();
    let mut littoral = String::new();
    let mut i = 0usize;

    macro_rules! vider {
        () => {
            if !littoral.is_empty() {
                segments.push(Sg::plat(std::mem::take(&mut littoral), gras, italique));
            }
        };
    }

    while i < chars.len() {
        let c = chars[i];
        match c {
            '\\' => {
                // Séquence échappée : le caractère suivant est littéral.
                littoral.push('\\');
                if let Some(&suivant) = chars.get(i + 1) {
                    littoral.push(suivant);
                }
                i += 2;
            }
            '`' => {
                if let Some(fin) = chars[i + 1..].iter().position(|x| *x == '`') {
                    let code: String = chars[i + 1..i + 1 + fin].iter().collect();
                    vider!();
                    segments.push(Sg { texte: code, gras: false, italique: false, mono: true, lien: None });
                    i += fin + 2;
                } else {
                    littoral.push(c);
                    i += 1;
                }
            }
            '[' => {
                // Lien `[label](cible)` — cible entre parenthèses équilibrées, `<>` toléré.
                if let Some((label, cible, fin)) = lien_apres_bracket(&chars, i) {
                    vider!();
                    for mut sg in inline(&label, gras, italique) {
                        sg.lien = Some(cible.clone());
                        segments.push(sg);
                    }
                    i = fin;
                } else {
                    littoral.push(c);
                    i += 1;
                }
            }
            '*' | '_' => {
                let triple = c == '*' && chars.get(i + 1) == Some(&'*') && chars.get(i + 2) == Some(&'*');
                let double = !triple && chars.get(i + 1) == Some(&c);
                let garde = c != '_' || i == 0 || !chars[i - 1].is_alphanumeric();
                if triple {
                    // `***x***` = gras + italique.
                    if let Some(fin) = fermeture_triple(&chars, i + 3) {
                        let inner: String = chars[i + 3..fin].iter().collect();
                        vider!();
                        segments.extend(inline(&inner, true, true));
                        i = fin + 3;
                        continue;
                    }
                    littoral.push_str("***");
                    i += 3;
                    continue;
                }
                let largeur = if double && garde { 2 } else { 1 };
                if double && garde {
                    if let Some(fin) = fermeture_marker(&chars, i + 2, Att::Gras, true) {
                        let inner: String = chars[i + 2..fin].iter().collect();
                        let (g2, i2) = if c == '*' { (true, italique) } else { (gras, true) };
                        vider!();
                        segments.extend(inline(&inner, g2, i2));
                        i = fin + 2;
                        continue;
                    }
                } else if c == '*' && !double && garde {
                    if let Some(fin) = fermeture_marker(&chars, i + 1, Att::Ital, false) {
                        let inner: String = chars[i + 1..fin].iter().collect();
                        vider!();
                        segments.extend(inline(&inner, gras, true));
                        i = fin + 1;
                        continue;
                    }
                }
                littoral.extend(std::iter::repeat(c).take(largeur));
                i += largeur;
            }
            _ => {
                littoral.push(c);
                i += 1;
            }
        }
    }
    vider!();
    segments
}

/// Cherche la fermeture d'un marker (`**`/`*`) à partir de `debut` — contenu non vide
/// requis. Pur.
fn fermeture_marker(chars: &[char], debut: usize, kind: Att, double: bool) -> Option<usize> {
    let mut i = debut;
    while i < chars.len() {
        let c = chars[i];
        let same = if double {
            c == '*' && chars.get(i + 1) == Some(&'*') && kind == Att::Gras
        } else {
            c == '*' && kind == Att::Ital
        };
        if same && i > debut {
            return Some(i);
        }
        if c == '\\' {
            i += 1;
        }
        i += 1;
    }
    None
}

/// Cherche la fermeture d'un `***` à partir de `debut` — contenu non vide requis. Pur.
fn fermeture_triple(chars: &[char], debut: usize) -> Option<usize> {
    let mut i = debut;
    while i + 2 < chars.len() {
        if chars[i] == '*' && chars[i + 1] == '*' && chars[i + 2] == '*' && i > debut {
            return Some(i);
        }
        if chars[i] == '\\' {
            i += 1;
        }
        i += 1;
    }
    None
}

/// `[label](cible)` à partir du `[` en position `i` : `(label, cible dégrossie, index de fin)`.
/// La cible peut être entre `<>` ; les parenthèses internes sont équilibrées. Pur.
fn lien_apres_bracket(chars: &[char], i: usize) -> Option<(String, String, usize)> {
    debug_assert_eq!(chars.get(i), Some(&'['));
    let fin_label = chars[i + 1..].iter().position(|c| *c == ']')? + i + 1;
    let label: String = chars[i + 1..fin_label].iter().collect();
    let mut j = fin_label + 1;
    while j < chars.len() && chars[j].is_whitespace() {
        j += 1;
    }
    if chars.get(j) != Some(&'(') {
        return None;
    }
    let mut profondeur = 1usize;
    let mut k = j + 1;
    while k < chars.len() && profondeur > 0 {
        match chars[k] {
            '(' => profondeur += 1,
            ')' => profondeur -= 1,
            _ => {}
        }
        if profondeur == 0 {
            break;
        }
        k += 1;
    }
    if profondeur != 0 {
        return None;
    }
    let brut: String = chars[j + 1..k].iter().collect();
    let brut = brut.trim();
    let cible = brut
        .strip_prefix('<')
        .and_then(|s| s.strip_suffix('>'))
        .map(str::to_owned)
        .unwrap_or_else(|| brut.to_owned());
    Some((label, cible, k + 1))
}

// --- Résolution des cibles de liens (contrat V2 [ADOPTED]) -----------------------------------------

/// Cible résolue d'un lien markdown — JAMAIS devinée, JAMAIS d'app externe lancée.
#[derive(Debug, Clone, PartialEq)]
pub enum CibleLien {
    /// Fichier résolu SOUS la racine ouverte (chemin absolu normalisé lexicalement).
    Projet(PathBuf),
    /// Chemin hors de la racine ouverte — refus typé « hors du projet ouvert — pas d'aperçu ».
    HorsProjet,
    /// `http://`, `https://`, `mailto:` — texte accentué sans geste en P4.
    Externe,
    /// Ancre `#…` (ou cible vide) — pas de navigation intra-doc en P4.
    Ancre,
}

/// Un lien de FICHIER (donc cliquable) si ce n'est ni externe ni ancre. Pur — sert à la
/// peinture (accent souligné vs accent seul).
pub fn est_lien_fichier(cible: &str) -> bool {
    let cible = cible.trim();
    !cible.is_empty() && !est_externue(cible) && !cible.starts_with('#')
}

/// `http://` / `https://` / `mailto:` (insensible à la casse). Pur.
pub fn est_externue(cible: &str) -> bool {
    let bas = cible.trim().to_ascii_lowercase();
    bas.starts_with("http://") || bas.starts_with("https://") || bas.starts_with("mailto:")
}

/// Résout la cible d'un lien : relatif au dossier du fichier porteur, absolu dans la racine
/// acceptée s'il résout SOUS elle. Normalisation LEXICALE (aucun accès disque — pur).
pub fn resoudre_lien(cible: &str, dossier_porteur: &Path, racine: &Path) -> CibleLien {
    let cible = cible.trim();
    if cible.is_empty() || cible.starts_with('#') {
        return CibleLien::Ancre;
    }
    if est_externue(cible) {
        return CibleLien::Externe;
    }
    // Fragment d'ancre : la cible résout sans lui (« doc.md#section » → « doc.md »).
    let chemin = cible.split('#').next().unwrap_or(cible);
    if chemin.is_empty() {
        return CibleLien::Ancre;
    }
    let brut = if Path::new(chemin).is_absolute() {
        PathBuf::from(chemin)
    } else {
        dossier_porteur.join(chemin)
    };
    let norm = normaliser_lex(&brut);
    if norm.starts_with(racine) {
        CibleLien::Projet(norm)
    } else {
        CibleLien::HorsProjet
    }
}

/// Normalisation lexicale d'un chemin : `.`/`..` résolus, `..` au-dessus de la racine ignorée
/// (jamais d'évasion par le parseur). Pur.
fn normaliser_lex(chemin: &Path) -> PathBuf {
    let mut sortie = PathBuf::new();
    for composant in chemin.components() {
        use std::path::Component::*;
        match composant {
            CurDir => {}
            ParentDir => {
                sortie.pop();
            }
            c => sortie.push(c.as_os_str()),
        }
    }
    sortie
}

// --- Tests PURS : par bloc, par cas de queue, par cible (matrice E10-REQ-01/02) --------------------

#[cfg(test)]
mod tests {
    use super::*;

    fn segments(texte: &str) -> Vec<Sg> {
        inline(texte, false, false)
    }

    fn texte_de(segments: &[Sg]) -> String {
        segments.iter().map(|s| s.texte.as_str()).collect()
    }

    // --- Blocs --------------------------------------------------------------------------

    #[test]
    fn titre_h1_a_h6() {
        for niveau in 1..=6 {
            let dièses = "#".repeat(niveau);
            let DocMd { blocs, .. } = parse(&format!("{dièses} Titre {niveau}"));
            assert_eq!(
                blocs,
                vec![BlocMd::Titre { niveau: niveau as u8, segments: vec![Sg::plat(format!("Titre {niveau}"), false, false)] }],
                "niveau {niveau}"
            );
        }
        // `#######` (7 dièses) n'est PAS un titre.
        let DocMd { blocs, .. } = parse("####### trop");
        assert!(matches!(blocs.first(), Some(BlocMd::Paragraphe(_))));
    }

    #[test]
    fn graisse_italique_et_imbrication() {
        // Graisse simple.
        assert_eq!(
            segments("**gras**"),
            vec![Sg { texte: "gras".into(), gras: true, italique: false, mono: false, lien: None }]
        );
        // Italique simple.
        assert_eq!(
            segments("*ital*"),
            vec![Sg { texte: "ital".into(), gras: false, italique: true, mono: false, lien: None }]
        );
        // Gras + italique (***x***).
        let s = segments("***les deux***");
        assert_eq!(texte_de(&s), "les deux");
        assert!(s.iter().all(|sg| sg.gras && sg.italique));
        // Imbrication : gras contenant de l'italique.
        let s = segments("**gras *ital* gras**");
        assert_eq!(texte_de(&s), "gras ital gras");
        assert!(s[0].gras && s[1].italique && s[2].gras);
        // soulignement `_` avec garde snake_case : inchangé.
        assert_eq!(texte_de(&segments("snake_case_word")), "snake_case_word");
    }

    #[test]
    fn listes_puces_et_numberotees() {
        let DocMd { blocs, .. } = parse("- un\n- deux");
        assert!(matches!(
            &blocs[0],
            BlocMd::Liste { ordee: false, items } if items.len() == 2 && items[0].1 == vec![Sg::plat("un", false, false)]
        ), "{blocs:?}");

        let DocMd { blocs, .. } = parse("1. premier\n2. second");
        assert!(matches!(&blocs[0], BlocMd::Liste { ordee: true, items } if items.len() == 2 && items[0].0 == "1."));
    }

    #[test]
    fn citation_et_ligne_horizontale() {
        let DocMd { blocs, .. } = parse("> première\n> seconde");
        assert!(matches!(&blocs[0], BlocMd::Citation(l) if l.len() == 2));

        for hr in ["---", "***", "___", "- - -"] {
            let DocMd { blocs, .. } = parse(hr);
            assert_eq!(blocs, vec![BlocMd::LigneHorizontale], "hr {hr:?}");
        }
    }

    #[test]
    fn code_inline_et_bloc() {
        let s = segments("voici `du code` ici");
        assert_eq!(s.len(), 3);
        assert!(s[1].mono && s[1].texte == "du code");
        assert!(!s[0].mono && !s[2].mono);

        let DocMd { blocs, .. } = parse("avant\n\n```rust\nlet x = 1;\n```\naprès");
        assert!(matches!(&blocs[1], BlocMd::CodeBloc { code } if code == "let x = 1;"), "{blocs:?}");
        // Fence NON fermé (E10-REQ-02, plan ligne STREAM) : TOUTE la fence part en queue brute
        // verbatim — aucun marqueur de fence rendu pendant le stream.
        let DocMd { blocs, brut_queue } = parse("```\non ouvre pas");
        assert!(blocs.is_empty(), "fence ouverte = queue, pas de bloc : {blocs:?}");
        assert_eq!(brut_queue, "```\non ouvre pas");
    }

    #[test]
    fn liens_label_et_cible() {
        let s = segments("[doc](../docs/x.md)");
        assert_eq!(s.len(), 1);
        assert_eq!(s[0].lien.as_deref(), Some("../docs/x.md"));
        assert_eq!(s[0].texte, "doc");

        // Label enrichi : plusieurs segments, même cible.
        let s = segments("[**gras** ici](cible.md)");
        assert_eq!(texte_de(&s), "gras ici");
        assert!(s.iter().all(|sg| sg.lien.as_deref() == Some("cible.md")));
        assert!(s[0].gras);

        // Cible entre <> (chemin avec espace).
        let s = segments("[mon doc](<mes docs/x.md>)");
        assert_eq!(s[0].lien.as_deref(), Some("mes docs/x.md"));

        // Crochets non lien : littéraux.
        assert_eq!(texte_de(&segments("[pas un lien]")), "[pas un lien]");
    }

    #[test]
    fn table_simple_cellules_et_brutes() {
        let source = "| a | b |\n|---|---|\n| 1 | 2 |";
        let DocMd { blocs, .. } = parse(source);
        let Some(BlocMd::Table { lignes, brutes }) = blocs.first() else { panic!("table attendue : {blocs:?}") };
        assert_eq!(lignes.len(), 2);
        assert_eq!(texte_de(&lignes[0][0]), "a");
        assert_eq!(texte_de(&lignes[1][1]), "2");
        // Les lignes SOURCES sont conservées telles que lues (repli « table trop large »).
        assert_eq!(brutes, &["| a | b |", "|---|---|", "| 1 | 2 |"].map(|s| s.to_owned()));
    }

    #[test]
    fn paragraphes_joints_lignes_continues() {
        let DocMd { blocs, .. } = parse("ligne un\nligne deux\n\nnouveau");
        assert_eq!(blocs.len(), 2);
        assert!(matches!(&blocs[0], BlocMd::Paragraphe(s) if texte_de(s) == "ligne un ligne deux"));
    }

    // --- Cas de queue brute (E10-REQ-02 — jamais de marqueurs parasites) -------------------------

    #[test]
    fn queue_fence_non_fermee() {
        let (rendable, queue) = separer_rendable("# titre\n\ntexte\n\n```rust\nlet x = ");
        assert_eq!(rendable, "# titre\n\ntexte\n\n");
        assert_eq!(queue, "```rust\nlet x = ");
        // Le rendable ne porte AUCUN marqueur de fence.
        assert!(!rendable.contains("```"));
    }

    #[test]
    fn queue_inline_inacheve() {
        // Graisse ouverte.
        let (_, queue) = separer_rendable("texte **gras");
        assert_eq!(queue, "**gras");
        // Backtick orphelin.
        let (_, queue) = separer_rendable("texte `code");
        assert_eq!(queue, "`code");
        // Lien à moitié reçu : `[label](` sans `)`.
        let (_, queue) = separer_rendable("voici [doc](chemin et ");
        assert!(queue.starts_with("[doc]("), "queue : {queue:?}");
        // complet : rien en queue.
        let (rendable, queue) = separer_rendable("**gras** et `code` et [x](y.md)");
        assert_eq!(queue, "");
        assert_eq!(rendable, "**gras** et `code` et [x](y.md)");
    }

    #[test]
    fn troncature_au_plafond_degrade_en_brut() {
        // Simulation d'une coupe 256 KiB : la queue non rendable reste TELLE QUE LUE, sans
        // marqueur parasite rendu (le parseur ne voit que le préfixe rendable).
        let mut gros = String::new();
        for i in 0..200 {
            gros.push_str(&format!("ligne {i} **gras**\n"));
        }
        gros.push_str("coupé au milieu d'un paragraphe sans fin");
        let doc = parse(&gros);
        assert!(doc.brut_queue.is_empty(), "texte complet = pas de queue");
        // Coupe au milieu d'une graisse :
        let coupe = format!("{}fin **intro", &gros[..gros.len() - 40]);
        let doc = parse(&coupe);
        assert!(doc.brut_queue.ends_with("**intro"), "queue brute telle que lue : {:?}", doc.brut_queue);
        // Aucun bloc rendu ne contient de marqueur `**` visible.
        for bloc in &doc.blocs {
            let texte = match bloc {
                BlocMd::Paragraphe(s) | BlocMd::Titre { segments: s, .. } => texte_de(s),
                _ => String::new(),
            };
            assert!(!texte.contains("**"), "marqueur parasite rendu : {texte:?}");
        }
    }

    // --- Résolution des cibles --------------------------------------------------------------------

    fn racine() -> std::path::PathBuf {
        std::path::Path::new("/projet").to_path_buf()
    }

    #[test]
    fn cible_projet_relatif_et_absolu() {
        let porteur = std::path::Path::new("/projet/_bmad-output/docs");
        // Relatif au dossier porteur, sous la racine.
        assert_eq!(
            resoudre_lien("../chat/x.jsonl", porteur, &racine()),
            CibleLien::Projet(std::path::Path::new("/projet/_bmad-output/chat/x.jsonl").to_path_buf())
        );
        // Absolu sous la racine : accepté.
        assert_eq!(
            resoudre_lien("/projet/_bmad-output/a.md", porteur, &racine()),
            CibleLien::Projet(std::path::Path::new("/projet/_bmad-output/a.md").to_path_buf())
        );
        // `.` et `..` normalisés lexicalement : `sous` résolu puis retiré — le fichier est
        // bien DOSSIER/x.md (le `..` annule `sous`, pas `docs`).
        assert_eq!(
            resoudre_lien("./sous/../x.md", porteur, &racine()),
            CibleLien::Projet(std::path::Path::new("/projet/_bmad-output/docs/x.md").to_path_buf())
        );
    }

    #[test]
    fn cible_hors_projet_refusee() {
        let porteur = std::path::Path::new("/projet/_bmad-output/docs");
        // Évasion par `..` au-delà de la racine : trois niveaux depuis `docs` sortent de
        // `/projet` (docs → _bmad-output → projet → /).
        assert_eq!(resoudre_lien("../../../etc/passwd", porteur, &racine()), CibleLien::HorsProjet);
        // Absolu hors racine.
        assert_eq!(resoudre_lien("/home/gilles/x.md", porteur, &racine()), CibleLien::HorsProjet);
    }

    #[test]
    fn cible_externue_et_ancre() {
        let porteur = std::path::Path::new("/projet/_bmad-output");
        for ext in ["http://exemple.fr", "https://exemple.fr/x", "mailto:a@b.fr", "HTTP://A.B"] {
            assert_eq!(resoudre_lien(ext, porteur, &racine()), CibleLien::Externe, "{ext}");
            assert!(est_externue(ext));
            assert!(!est_lien_fichier(ext));
        }
        assert_eq!(resoudre_lien("#section", porteur, &racine()), CibleLien::Ancre);
        assert_eq!(resoudre_lien("", porteur, &racine()), CibleLien::Ancre);
        // Fragment sur cible fichier : résout sans le fragment.
        assert_eq!(
            resoudre_lien("x.md#section", porteur, &racine()),
            CibleLien::Projet(std::path::Path::new("/projet/_bmad-output/x.md").to_path_buf())
        );
        // Lien de fichier (donc cliquable).
        assert!(est_lien_fichier("docs/x.md"));
    }
}
