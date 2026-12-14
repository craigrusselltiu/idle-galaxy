//! Prints where an address's star is, in kly: `cargo run -p cosmos_core --example where -- ADDR`.

use cosmos_core::address::Address;
use cosmos_core::star::star;
use cosmos_core::UNIVERSE_SEED;

fn main() {
    let text = std::env::args().nth(1).expect("an address");
    let a = Address::decode(&text).expect("a valid address");
    let p = star(UNIVERSE_SEED, a.star).pos_kly;
    println!("{},{},{}", p.x, p.y, p.z);
}
