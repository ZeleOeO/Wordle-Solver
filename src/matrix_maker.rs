use std::{
    fs::{self, File},
    io::Write,
};

pub fn read_file(file_path: &str) -> Vec<String> {
    println!("{:?}", file_path);
    let content = fs::read_to_string(file_path).expect("Should've read file");
    content
        .lines()
        .map(|s| s.trim().to_uppercase().to_string())
        .filter(|s| !s.is_empty())
        .collect()
}

pub fn matrix_maker() -> std::io::Result<()> {
    let guesses = read_file("src/valid-wordle-words.txt");
    let answers = read_file("src/active_words.txt");

    let mut matrix = vec![0u8; guesses.len() * answers.len()];

    for (gidx, guess) in guesses.iter().enumerate() {
        for (aidx, answer) in answers.iter().enumerate() {
            let pattern_id = calculate_pattern(guess, answer);
            matrix[gidx * answers.len() + aidx] = pattern_id as u8;
        }
    }
    let mut file = File::create("src/matrix.bin")?;
    file.write_all(&matrix)?;
    Ok(())
}

fn calculate_pattern(guess: &str, answer: &str) -> u32 {
    let g = guess.as_bytes();
    let a = answer.as_bytes();

    let mut num = [0; 5];
    let mut used = [false; 5];

    for i in 0..5 {
        if g[i] == a[i] {
            num[i] = 2;
            used[i] = true;
        }
    }

    for i in 0..5 {
        if num[i] == 2 {
            continue;
        }

        for j in 0..5 {
            if !used[j] && g[i] == a[j] {
                num[i] = 1;
                used[j] = true;
                break;
            }
        }
    }

    let mut id = 0;
    let weights = [1, 3, 9, 27, 81];
    for i in 0..5 {
        id += (num[i] as u32) * weights[i];
    }
    id
}
