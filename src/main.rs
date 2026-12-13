#[allow(unused_imports)]
use rand::rngs::{StdRng, SysRng};
use rand::seq::{IndexedRandom, SliceRandom};
use rand::{RngExt, SeedableRng, random};

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ";
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz";
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*";
const ALL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
// Constants are good here because it makes the intent clear to the compiler, and allows it to treat them as fixed values.

fn main() {
    // generate_8() creates a string, and then moves ownership to password_8, and that's why main can print it.
    let password_8 = generate_8();
    println!("8: {}", password_8);

    let password_16 = generate_16();
    println!("16: {}", password_16);

    let password_32 = generate_32();
    println!("32: {}", password_32);

    let password_64 = generate_64();
    println!("64: {}", password_64);

    let password_128 = generate_128();
    println!("128: {}", password_128);
}

fn generate_8() -> String {
    // Here, you're promising to return a STRING.
    let mut rng = rand::rng(); // RNG ALSO needs mut here because every time you ask for a value, its state changes. It can't change if it's immutable.
    let mut password_8 = String::new(); // Generated empty string mutable so we can put the shuffled characters in.

    // This loop generates the 8 character password
    for i in 0..8 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char; // You still need to have this as char as this gives you a u8 byte,
        password_8.push(ch); // then this little fucker takes that char, and pushes it to the password string.
    }
    return password_8; // You return OUTSIDE of the loop, because if you do return INSIDE the loop, it will only do it ONCE, and not go through the entire range.
}

fn generate_16() -> String {
    let mut rng = rand::rng();
    let mut password_16 = String::new();

    for i in 0..16 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_16.push(ch);
    }
    return password_16; // Remember to make these different here, you don't want the main function getting
    // confused and printing out password_8 over and over or something.
}

fn generate_32() -> String {
    // Here, you're promising to return a STRING.
    let mut rng = rand::rng();
    let mut password_32 = String::new();

    for i in 0..33 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_32.push(ch);
    }
    return password_32;
}

fn generate_64() -> String {
    // Here, you're promising to return a STRING.
    let mut rng = rand::rng();
    let mut password_64 = String::new();

    for i in 0..64 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_64.push(ch);
    }
    return password_64;
}

fn generate_128() -> String {
    // Here, you're promising to return a STRING.
    let mut rng = rand::rng();
    let mut password_128 = String::new();

    for i in 0..128 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_128.push(ch);
    }
    return password_128;
}
