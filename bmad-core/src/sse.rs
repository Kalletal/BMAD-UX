//! Parseur de frames SSE pur (E06-REQ-02 / AD-3) — livraison story « conversation live ».
//!
//! Le format OpenAI est un sous-ensemble trivial de SSE : des lignes `data: {…}` séparées par
//! des lignes vides, closes par `data: [DONE]`. Ce module ne connaît NI le HTTP NI le réseau :
//! il reçoit des octets du flux (découpés comme le TCP les découpe — jamais aux frontières des
//! lignes, jamais au milieu d'un caractère multi-octets sans perte) et rend des [`Frame`] typées.
//! Defensif par contrat (esprit EDGE_CORRUPT) : commentaires `:`, champs inconnus (`event:`,
//! `id:`, `retry:`), lignes vides et data vides sont ignorés ; une ligne incomplète en fin de
//! flux est abandonnée, jamais paniquée ; un octet non UTF-8 dans une ligne data ne fait pas
//! échouer le parseur (perte locale sur cette ligne seulement).
//!
//! Zéro dépendance : `std` seul (AD-1 — parsers purs dans core).

/// Une frame SSE complétée : payload `data:` brut, ou le sentinelle de fin `[DONE]`.
#[derive(Debug, Clone, PartialEq, Eq)]
pub enum Frame {
    /// Ligne `data:` complétée — payload déjà débarrassé du préfixe `data:` et d'UN espace
    /// optionnel de séparation (convention SSE) ; jamais vide (les data vides sont ignorées).
    Data(String),
    /// `data: [DONE]` — le serveur clôt le tour (AD-3).
    Done,
}

/// Borne de longueur d'une ligne SSE (quelques MiB suffisent largement aux frames OpenAI) :
/// un serveur qui débite des octets sans jamais de `\n` ne doit pas pouvoir faire gonfler le
/// buffer indéfiniment — la ligne qui déborde est jetée, le parseur continue.
pub const LIGNE_SSE_MAX: usize = 4 * 1024 * 1024;

/// Parseur incrémental : le buffer porte la ligne en cours entre deux appels à [`ParseurSse::pousser`].
#[derive(Default)]
pub struct ParseurSse {
    buf: Vec<u8>,
}

impl ParseurSse {
    pub fn new() -> Self {
        Self::default()
    }

    /// Nourrit le parseur avec un fragment du flux byte par byte ; rend les frames complétées
    /// par CE fragment (le reste attend la suite — un `data:` peut être coupé en plein milieu
    /// par les découpages TCP). Appeler [`ParseurSse::fermer`] en fin de flux pour l'abandon
    /// défensif de la ligne incomplète.
    pub fn pousser(&mut self, octets: &[u8]) -> Vec<Frame> {
        self.buf.extend_from_slice(octets);
        let mut frames = Vec::new();
        // Ligne bornée : sans `\n` au-delà de la borne, la ligne courante est du déchet — jetée,
        // le buffer ne peut jamais dépasser `LIGNE_SSE_MAX` + le fragment courant.
        if self.buf.len() > LIGNE_SSE_MAX && !self.buf.contains(&b'\n') {
            self.buf.clear();
        }
        while let Some(pos) = self.buf.iter().position(|o| *o == b'\n') {
            let ligne: Vec<u8> = self.buf.drain(..=pos).collect();
            // Ligne clôturée mais démesurée : jetée aussi (honnête), jamais analysée.
            if ligne.len() > LIGNE_SSE_MAX + 2 {
                continue;
            }
            let ligne = enlever_cr(&ligne);
            if let Some(frame) = analyser_ligne(&ligne) {
                frames.push(frame);
            }
        }
        frames
    }

    /// Fin de flux : une ligne `data:` jamais clôturée par `\n` est un artefact tronqué —
    /// abandonnée proprement (jamais de frame fantôme, jamais de panique).
    pub fn fermer(mut self) -> Vec<Frame> {
        self.buf.clear();
        Vec::new()
    }
}

fn enlever_cr(ligne: &[u8]) -> &[u8] {
    // Le drain inclut le `\n` de la ligne : on retire d'abord lui, puis un `\r` de CRLF.
    let sans_lf = ligne.strip_suffix(b"\n").unwrap_or(ligne);
    if sans_lf.last() == Some(&b'\r') { &sans_lf[..sans_lf.len() - 1] } else { sans_lf }
}

/// Une ligne SSE complétée → frame, ou `None` si la ligne est du bruit contractuel
/// (vide, commentaire, champ inconnu). Seules les lignes `data:` produisent une frame.
fn analyser_ligne(ligne: &[u8]) -> Option<Frame> {
    if ligne.is_empty() {
        return None; // séparateur d'événement : rien à produire.
    }
    let prefixe = b"data:";
    if ligne.starts_with(prefixe) {
        let mut payload = &ligne[prefixe.len()..];
        if payload.first() == Some(&b' ') {
            payload = &payload[1..]; // UN espace de séparation optionnel (convention SSE).
        }
        if payload.is_empty() {
            return None; // keep-alive / data vide : ignoré.
        }
        let texte = String::from_utf8_lossy(payload).into_owned();
        if texte.trim() == "[DONE]" {
            return Some(Frame::Done);
        }
        return Some(Frame::Data(texte));
    }
    None // commentaires (":…"), event:, id:, retry: — hors contrat OpenAI : ignorés.
}

// --- Tests : fixtures de frames, zéro réseau ------------------------------------------------------

#[cfg(test)]
mod tests {
    use super::*;

    /// Flux nominal OpenAI : deux data + [DONE], découpés en UN seul fragment.
    #[test]
    fn flux_nominal_un_fragment() {
        let brut = "data: {\"a\":1}\n\ndata: {\"b\":2}\n\ndata: [DONE]\n\n";
        let mut p = ParseurSse::new();
        let frames = p.pousser(brut.as_bytes());
        assert_eq!(
            frames,
            vec![
                Frame::Data("{\"a\":1}".to_owned()),
                Frame::Data("{\"b\":2}".to_owned()),
                Frame::Done,
            ]
        );
    }

    /// Découpage TCP arbitraire : une frame coupée en plein milieu (y compris au milieu d'un
    /// caractère multi-octets) se recompose sans perte — les octets attendent leur `\n`.
    #[test]
    fn frame_coupee_en_pli_milieu_recomposee() {
        let brut = "data: {\"texte\":\"ééé\"}\ndata: [DONE]\n".as_bytes();
        let mut p = ParseurSse::new();
        // Coupe au milieu du « é » (2 octets) : fragment 1 s'arrête sur un octet orphelin.
        let coupe = brut.iter().position(|o| *o == 0xc3).unwrap();
        let mut attendus = Vec::new();
        attendus.extend(p.pousser(&brut[..coupe + 1]));
        assert!(attendus.is_empty(), "aucune frame complétée : la ligne n'a pas de \\n");
        attendus.extend(p.pousser(&brut[coupe + 1..]));
        assert_eq!(
            attendus,
            vec![
                Frame::Data("{\"texte\":\"ééé\"}".to_owned()),
                Frame::Done,
            ]
        );
    }

    /// CRLF toléré, espaces optionnels après `data:`, commentaires et champs inconnus ignorés,
    /// data vides (keep-alive) ignorées.
    #[test]
    fn bruit_contractuel_ignore() {
        let brut = ": keep-alive\r\nevent: message\r\nid: 7\r\nretry: 100\r\ndata:\r\ndata: {\"x\":1}\r\ndata:[DONE]\r\n";
        let mut p = ParseurSse::new();
        let frames = p.pousser(brut.as_bytes());
        assert_eq!(frames, vec![Frame::Data("{\"x\":1}".to_owned()), Frame::Done]);
    }

    /// Ligne démesurée sans `\n` : le buffer est borné (ligne jetée), le parseur continue —
    /// un serveur malveillant ne peut pas faire gonfler la mémoire indéfiniment.
    #[test]
    fn ligne_demesuree_sans_nl_est_jetee() {
        let mut p = ParseurSse::new();
        let chunks = LIGNE_SSE_MAX / 2;
        assert!(p.pousser(&vec![b'a'; chunks]).is_empty());
        assert!(p.pousser(&vec![b'a'; chunks + 1]).is_empty(), "ligne jetée au-delà de la borne");
        // Le buffer a été vidé : la suite (ligne suivante valide) repart proprement.
        let frames = p.pousser(b"data: {\"x\":1}\n\n");
        assert_eq!(frames, vec![Frame::Data("{\"x\":1}".to_owned())]);
        // Ligne clôturée démesurée : jetée sans frame.
        let mut p2 = ParseurSse::new();
        assert!(p2.pousser(&vec![b'a'; LIGNE_SSE_MAX + 10]).is_empty());
        let frames = p2.pousser(b"\n");
        assert!(frames.is_empty(), "la ligne démesurée clôturée ne produit rien");
    }

    /// Octet non UTF-8 dans une ligne data : perte locale sur CETTE ligne, jamais de panique
    /// ni d'invalidation des frames voisines.
    #[test]
    fn non_utf8_perte_locale_seule() {
        let mut p = ParseurSse::new();
        let frames = p.pousser(b"data: {\"ok\":true}\ndata: \xff\xfe\n\ndata: [DONE]\n");
        assert_eq!(frames.len(), 3);
        assert!(matches!(&frames[0], Frame::Data(t) if t == "{\"ok\":true}"));
        assert!(matches!(&frames[1], Frame::Data(t) if !t.is_empty())); // lossy : contenu remplacé, ligne conservée.
        assert_eq!(frames[2], Frame::Done);
    }

    /// Fermeture sur ligne incomplète : abandon propre, aucune frame fantôme.
    #[test]
    fn fermer_abandonne_ligne_incomplete() {
        let mut p = ParseurSse::new();
        assert_eq!(p.pousser(b"data: {\"a\":1}\n").len(), 1);
        p.pousser(b"data: {\"b\""); // tronqué : jamais de \n.
        assert!(p.fermer().is_empty(), "la ligne tronquée est abandonnée, pas rendue");
    }
}