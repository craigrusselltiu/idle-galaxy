//! Pronounceable names grown from a seed. Players can rename what they discover; these are
//! what the charts say until then.

use crate::hash::Rng;

const ONSETS: &[&str] = &[
    "b", "c", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "v", "z", "th", "sh",
    "kh", "br", "dr", "tr", "vr", "st", "sk", "ph", "qu", "x", "y", "",
];
const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "ae", "ia", "io", "au", "y", "ei", "ou", "a", "e", "o"];
const CODAS: &[&str] = &["", "", "", "n", "r", "s", "l", "th", "x", "m", "rn", "nd", "s", "k"];
const GREEK: &[&str] = &["Alpha", "Beta", "Gamma", "Delta", "Epsilon", "Zeta", "Eta", "Theta", "Iota", "Kappa", "Lambda", "Sigma", "Tau", "Omega"];
const ROMAN: &[&str] = &["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];

fn word(rng: &mut Rng, syllables: u32) -> String {
    let mut s = String::new();
    for i in 0..syllables {
        s.push_str(rng.pick(ONSETS));
        s.push_str(rng.pick(VOWELS));
        if i + 1 == syllables || rng.f64() < 0.25 {
            s.push_str(rng.pick(CODAS));
        }
    }
    let mut c = s.chars();
    match c.next() {
        Some(f) => f.to_uppercase().collect::<String>() + c.as_str(),
        None => s,
    }
}

/// A star's chart name.
pub fn star_name(seed: u64) -> String {
    let mut rng = Rng::new(seed ^ 0x4E41_4D45);
    let syllables = 2 + (rng.f64() < 0.35) as u32;
    let base = word(&mut rng, syllables);
    match rng.below(10) {
        0 => format!("{} {}", rng.pick(GREEK), base),
        1 => format!("{base} {}", rng.below(90) + 10),
        2 => format!("{base} Prime"),
        _ => base,
    }
}

/// A planet's chart name: its star's name and its place in order.
pub fn planet_name(star: &str, index: usize) -> String {
    format!("{star} {}", ROMAN.get(index).copied().unwrap_or("XIII"))
}

#[cfg(test)]
mod tests {
    #[test]
    fn names_look_like_names() {
        for s in 0..200u64 {
            let n = super::star_name(s);
            assert!(n.len() >= 3 && n.len() <= 28, "{n}");
            assert!(n.chars().next().unwrap().is_uppercase(), "{n}");
        }
    }
}
