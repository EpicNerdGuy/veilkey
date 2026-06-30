# veilkey

A simple command-line tool written in Rust for XOR string obfuscation. It takes user input, scrambles it using a hardcoded key, and outputs the resulting obfuscated bytes in hexadecimal format.

## Usage

1. Clone the repository:

```bash
git clone git@github.com:EpicNerdGuy/veilkey.git
cd veilkey

```

2. Compile and run the Rust code:

```bash
rustc obfuscated_xor.rs
./obfuscated_xor.exe

```

*(Note: If you convert this to a full Cargo project in the future, you can simply use `cargo run`)*

## Example

```text
Enter a string to obfuscate:
hello

Obfuscated result (in hex):
1e 00 05 00 04 

```
