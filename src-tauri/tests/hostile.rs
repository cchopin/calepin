//! Textes hostiles : données aléatoires et longues lignes conçues pour ralentir l'analyse.
use std::panic::{catch_unwind, AssertUnwindSafe};
use std::time::{Duration, Instant};

use carnet_lib::{actions, chiffrement, liens, recherche, secrets};

/// Générateur simple, toujours le même : un échec se rejoue.
struct Hasard(u64);

impl Hasard {
    fn suivant(&mut self, n: usize) -> usize {
        self.0 ^= self.0 << 13;
        self.0 ^= self.0 >> 7;
        self.0 ^= self.0 << 17;
        (self.0 % n as u64) as usize
    }
}

const MORCEAUX: [&str; 40] = [
    "[[", "]]", "[", "]", "(", ")", "`", "```", "~~~", "|", "\\", "#", "@", "http", "://", "---", "\n", "\r\n", "\r", " ", "\t", "é",
    "e\u{301}", "İ", "ß", "ﬁ", "\u{1F469}\u{200D}\u{1F4BB}", "\u{202E}", "\0", "Plan", "plan", "tags:", "- [ ] ", "(2026-13-45)", "password=",
    "Œ", "\u{FEFF}", ".md", "/", "ΐ",
];

fn texte(h: &mut Hasard) -> String {
    (0..h.suivant(40)).map(|_| MORCEAUX[h.suivant(MORCEAUX.len())]).collect()
}

const TOURS: u64 = 3000;

#[test]
fn aucun_texte_aleatoire_ne_fait_paniquer_l_analyse() {
    for graine in 1..=TOURS {
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let (a, b, requete) = (texte(&mut h), texte(&mut h), texte(&mut h));
        let passage = recherche::Passage::nouveau(h.suivant(4), h.suivant(30), h.suivant(30));
        let resultat = catch_unwind(AssertUnwindSafe(|| {
            let mut index = recherche::Index::default();
            index.definir("pro", "a.md", &a, 0);
            index.definir("pro", "Plan.md", &b, 0);
            index.chercher(&requete, None, 10);
            index.retroliens("pro", "Plan.md");
            index.tags(None);
            for mention in index.mentions("pro", "Plan.md") {
                let p = recherche::Passage::nouveau(mention.ligne, mention.debut, mention.fin);
                index.lier_mention("pro", &mention.chemin, &a, p, "Plan.md");
            }
            recherche::lier(&a, passage, "Plan", "Plan");
            liens::reecrire(&a, |c| Some(format!("{c}x")));
            actions::extraire("a.md", &a);
            secrets::analyser("a.md", &a, &Default::default());
        }));
        assert!(resultat.is_ok(), "graine {graine} : {a:?} / {b:?} / {requete:?}");
    }
}

#[test]
fn un_flux_de_filtre_aleatoire_est_refuse_sans_paniquer() {
    for graine in 1..=TOURS {
        let mut h = Hasard(graine.wrapping_mul(0x9E37_79B9_7F4A_7C15));
        let octets: Vec<u8> = (0..h.suivant(80)).map(|_| b"0123+abcdef\0\xff\n"[h.suivant(14)]).collect();
        assert!(chiffrement::filtre::servir(&mut octets.as_slice(), &mut Vec::new()).is_err());
        assert!(chiffrement::dechiffrer(&octets, "AGE-SECRET-KEY-PQ-1").is_err());
    }
}

#[test]
fn une_longue_ligne_hostile_s_analyse_vite() {
    let n = 400_000;
    let croissants: String = (1..900).map(|k| "`".repeat(k) + " ").collect();
    for (nom, ligne) in [
        ("crochets", "[".repeat(n)),
        ("crochets espacés", "[ ".repeat(n / 2)),
        ("doubles crochets", "[[a ".repeat(n / 4)),
        ("libellés imbriqués", "[".repeat(n / 2) + &"]".repeat(n / 2)),
        ("libellés fermés", "[a]".repeat(n / 3)),
        ("liens sans fin", "[a](".repeat(n / 4)),
        ("accents graves", croissants),
        ("citations", "> ".repeat(n / 2)),
        ("tags", "#a/".repeat(n / 3)),
        ("espaces", " ".repeat(n)),
        ("arobases", " @a".repeat(n / 3)),
    ] {
        let source = format!("{ligne} Plan");
        let depart = Instant::now();
        let mut index = recherche::Index::default();
        index.definir("pro", "a.md", &source, 0);
        index.definir("pro", "Plan.md", "x", 0);
        index.mentions("pro", "Plan.md");
        index.retroliens("pro", "Plan.md");
        liens::reecrire(&source, |_| None);
        actions::extraire("a.md", &source);
        secrets::analyser("a.md", &source, &Default::default());
        assert!(depart.elapsed() < Duration::from_secs(5), "{nom}");
    }
}
