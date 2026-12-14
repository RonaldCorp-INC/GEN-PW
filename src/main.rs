#[allow(unused_imports)]
use rand::rngs::{StdRng, SysRng};
#[allow(unused_imports)]
use rand::seq::{IndexedRandom, SliceRandom};
#[allow(unused_imports)]
use rand::{RngExt, SeedableRng, random};

const UPPERCASE: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZ"; // Yeah, I know you're mad that I'm not using these.
const LOWERCASE: &str = "abcdefghijklmnopqrstuvwxyz"; // Please, it's 1.0, Shut the fuck up.
const DIGITS: &str = "0123456789";
const SYMBOLS: &str = "!@#$%^&*";
const ALL: &str = "ABCDEFGHIJKLMNOPQRSTUVWXYZabcdefghijklmnopqrstuvwxyz0123456789!@#$%^&*";
// Constants are good because it makes the intent clear to the compiler, allowing it to treat them as fixed values. Which they obviously are.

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
    let mut password_8 = String::new(); // Generated empty string, mutable so we can put the shuffled characters in.

    // This loop is repeated, and responsible for all generation.
    for i in 0..8 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char; // You need to have this as char as this gives you a u8 byte,
        password_8.push(ch); // then this little fucker takes that char, and pushes it to the password string.
    }
    return password_8; // You return OUTSIDE of the loop, because if you do return INSIDE the loop, it will only do it ONCE, and not go through the entire range.
}

fn generate_16() -> String {
    let mut rng = rand::rng();
    let mut password_16 = String::new();

    for i in 0..16 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char; // The asterisk here is so gay it's spinning in circles.
        password_16.push(ch);
    }
    return password_16; // Remember to make these numeric changes here, you don't want the main function getting
    // confused and printing out password_8 over and over. Different lengths should be different objects and owned
    // by different things.
}

fn generate_32() -> String {
    let mut rng = rand::rng();
    let mut password_32 = String::new();

    // Interestingly enough, you can tell the program to start at 0 or 1 or anything depending on the first number on the left of ..(other number)
    for i in 0..32 {
        // The "ch" variable is consistent across all the reused loops because we give ownership back to each
        // generation of "generate_X" in each new variation of it, so it's allowed to be the same.
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_32.push(ch);
    }
    return password_32;
}

fn generate_64() -> String {
    let mut rng = rand::rng();
    let mut password_64 = String::new();

    for i in 0..64 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_64.push(ch);
    }
    return password_64;
}

fn generate_128() -> String {
    let mut rng = rand::rng();
    let mut password_128 = String::new();

    for i in 0..128 {
        let ch = *ALL.as_bytes().choose(&mut rng).unwrap() as char;
        password_128.push(ch);
    }
    return password_128; // Better make that terminal big enough to display all of this on one line!
}
