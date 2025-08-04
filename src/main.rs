use flate2::read::GzDecoder; // Gzip decoder to decompress data from a reader
use flate2::write::GzEncoder; // Gzip encoder to compress data into a writer
use flate2::Compression;
use std::fs::File; // For opening and creating files
use std::io::{self, BufReader, BufWriter, Read, Write}; // I/O traits and buffered readers/writers for efficient file operations
use std::path::Path; // Path handling (not used directly here but useful for extension) // Enum to specify compression levels

fn main() {
    // Display the main menu
    println!("🗜️ File Compression Tool");
    println!("1. Compress a file");
    println!("2. Decompress a file");

    // Get the user's choice
    let choice = input("Enter your choice: ");

    match choice.trim() {
        // If user selects compression
        "1" => {
            let src = input("Source file path: "); // Prompt for source file
            let dest = input("Output .gz file path: "); // Prompt for destination .gz file
            if compress_file(&src, &dest).is_ok() {
                println!("✅ File compressed to '{}'", dest);
            } else {
                println!("❌ Compression failed.");
            }
        }
        // If user selects decompression
        "2" => {
            let src = input("Source .gz file path: "); // Prompt for compressed .gz file
            let dest = input("Output decompressed file path: "); // Prompt for output file
            if decompress_file(&src, &dest).is_ok() {
                println!("✅ File decompressed to '{}'", dest);
            } else {
                println!("❌ Decompression failed.");
            }
        }
        // Handle invalid input
        _ => println!("❌ Invalid choice."),
    }
}

// Compresses the file at `input_path` and writes a .gz file to `output_path`
fn compress_file(input_path: &str, output_path: &str) -> io::Result<()> {
    // 1. Open the source file for reading
    let input = File::open(input_path)?;
    let reader = BufReader::new(input); // Buffer the reader for efficient I/O

    // 2. Create the destination file for writing compressed data
    let output = File::create(output_path)?;
    let writer = BufWriter::new(output); // Buffer the writer for efficient I/O

    // 3. Initialize the Gzip encoder with default compression level
    let mut encoder = GzEncoder::new(writer, Compression::default());
    let mut buffer = Vec::new(); // Temporary buffer to hold file contents

    // 4. Read the entire file into memory
    BufReader::new(reader).read_to_end(&mut buffer)?;
    // 5. Write the buffered data into the encoder, which compresses it
    encoder.write_all(&buffer)?;
    // 6. Finish compression, writing Gzip footer (CRC, original size)
    encoder.finish()?;

    Ok(()) // Return success
}

// Decompresses the .gz file at `input_path` and writes the result to `output_path`
fn decompress_file(input_path: &str, output_path: &str) -> io::Result<()> {
    // 1. Open the .gz file for reading
    let input = File::open(input_path)?;
    // 2. Wrap the reader in a Gzip decoder to decompress on-the-fly
    let mut decoder = GzDecoder::new(BufReader::new(input));

    // 3. Create the destination file for writing decompressed data
    let output = File::create(output_path)?;
    let mut writer = BufWriter::new(output); // Buffer the writer

    let mut buffer = Vec::new(); // Temporary buffer for decompressed data
                                 // 4. Read all decompressed data into the buffer
    decoder.read_to_end(&mut buffer)?;
    // 5. Write the decompressed data to the output file
    writer.write_all(&buffer)?;

    Ok(()) // Return success
}

// Utility function to display a prompt and read user input from stdin
fn input(prompt: &str) -> String {
    print!("{}", prompt); // Display prompt without newline
    io::stdout().flush().unwrap(); // Ensure prompt is shown immediately
    let mut line = String::new(); // Buffer for user input
    io::stdin().read_line(&mut line).unwrap(); // Read input
    line.trim().to_string() // Remove whitespace and return
}
