//! Pronounceable names grown from a seed. Players can rename what they discover; these are
//! what the charts say until then.

use crate::hash::Rng;

const ONSETS: &[&str] = &["b", "c", "d", "f", "g", "h", "k", "l", "m", "n", "p", "r", "s", "t", "v", "z", "th", "sh", "br", "dr", "tr", "st", ""];
const VOWELS: &[&str] = &["a", "e", "i", "o", "u", "a", "e", "o", "ia", "ae"];
const CODAS: &[&str] = &["", "", "n", "r", "s", "l", "th", "x", "n", "s"];
const ROMAN: &[&str] = &["I", "II", "III", "IV", "V", "VI", "VII", "VIII", "IX", "X", "XI", "XII"];

fn word(rng: &mut Rng, syllables: u32) -> String {
    let mut s = String::new();
    for i in 0..syllables {
        s.push_str(rng.pick(ONSETS));
        s.push_str(rng.pick(VOWELS));
        if i + 1 == syllables || rng.f64() < 0.12 {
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
    let syllables = 2 + (rng.f64() < 0.2) as u32;
    word(&mut rng, syllables)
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
            assert!(n.len() >= 3 && n.len() <= 12, "{n}");
            assert!(n.chars().next().unwrap().is_uppercase(), "{n}");
        }
    }
}
