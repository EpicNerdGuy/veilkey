use std::io;

fn main(){
    let key= b"veilkey";
    let mut input = String::new();

    println!("Enter plaintext: ");
    io::stdin().read_line(&mut input).expect("Failed to read first string");

    let clean_input = input.trim();

    let mut obfuscated= Vec::new();
    for (i, byte) in clean_input.bytes().enumerate() {
        let key_byte = key[i % key.len()];
        let scrambled_byte = byte ^ key_byte;
        obfuscated.push(scrambled_byte);
    }

    println!("Obfuscated bytes: {:?}", obfuscated);
    

}