//! Addresses: a short code for every star and planet, the same on every machine.
//! `SSSS-SSSS-II[-P]`: the sector (three 12-bit coordinates in eight base-32 letters), the
//! star's index in it, and optionally the planet (1 is the innermost).

use crate::star::StarId;

const ALPHABET: &[u8; 32] = b"0123456789ABCDEFGHJKMNPQRSTVWXYZ";
const OFFSET: i32 = 2048;

#[derive(Clone, Copy, Debug, PartialEq, Eq, Hash)]
pub struct Address {
    pub star: StarId,
    pub planet: Option<u32>,
}

fn letter(v: u64) -> char {
    ALPHABET[(v & 31) as usize] as char
}

fn value(c: char) -> Option<u64> {
    let c = c.to_ascii_uppercase();
    // Read the letters people confuse with digits as those digits.
    let c = match c {
        'O' => '0',
        'I' | 'L' => '1',
        'U' => 'V',
        c => c,
    };
    ALPHABET.iter().position(|&a| a as char == c).map(|p| p as u64)
}

impl Address {
    pub fn star(star: StarId) -> Address {
        Address { star, planet: None }
    }

    pub fn planet(star: StarId, planet: u32) -> Address {
        Address { star, planet: Some(planet) }
    }

    pub fn encode(&self) -> String {
        let [x, y, z] = self.star.sector;
        let packed = ((x + OFFSET) as u64 & 0xfff) << 24 | ((y + OFFSET) as u64 & 0xfff) << 12 | ((z + OFFSET) as u64 & 0xfff);
        let mut s = String::with_capacity(16);
        for i in (0..8).rev() {
            s.push(letter(packed >> (i * 5)));
            if i == 4 {
                s.push('-');
            }
        }
        s.push('-');
        s.push(letter((self.star.index >> 5) as u64));
        s.push(letter(self.star.index as u64));
        if let Some(p) = self.planet {
            s.push('-');
            s.push_str(&(p + 1).to_string());
        }
        s
    }

    /// Reads an address back, forgiving case, spaces and look-alike letters.
    pub fn decode(text: &str) -> Option<Address> {
        let parts: Vec<&str> = text.trim().split('-').map(str::trim).collect();
        if parts.len() < 3 || parts.len() > 4 || parts[0].len() != 4 || parts[1].len() != 4 || parts[2].len() != 2 {
            return None;
        }
        let mut packed = 0u64;
        for c in parts[0].chars().chain(parts[1].chars()) {
            packed = packed << 5 | value(c)?;
        }
        let coord = |shift: u32| ((packed >> shift) & 0xfff) as i32 - OFFSET;
        let mut index = 0u32;
        for c in parts[2].chars() {
            index = index << 5 | value(c)? as u32;
        }
        let planet = match parts.get(3) {
            Some(p) => Some(p.parse::<u32>().ok().filter(|&n| (1..=32).contains(&n))? - 1),
            None => None,
        };
        Some(Address { star: StarId { sector: [coord(24), coord(12), coord(0)], index }, planet })
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn addresses_round_trip() {
        for (sector, index, planet) in [([0, 0, 0], 0, None), ([-937, 12, 455], 731, Some(4)), ([2047, -2048, -1], 1023, Some(0))] {
            let a = Address { star: StarId { sector, index }, planet };
            let s = a.encode();
            assert_eq!(Address::decode(&s), Some(a), "{s}");
            assert_eq!(Address::decode(&s.to_lowercase()), Some(a));
        }
        assert_eq!(Address::decode("nonsense"), None);
        assert_eq!(Address::decode("0000-0000-00-0"), None);
    }
}
