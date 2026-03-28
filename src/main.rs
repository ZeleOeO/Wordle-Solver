use std::{fs, io};

use crate::matrix_maker::read_file;
mod matrix_maker;

fn main() {
    let all_guesses = read_file("src/valid-wordle-words.txt");
    let active_answers = read_file("src/active_words.txt");
    let matrix = fs::read("src/matrix.bin").expect("Read failed");

    let mut survivors: Vec<usize> = (0..active_answers.len()).collect();

    println!("Wordle Solver Ready!");

    loop {
        println!("Words remaining: {}", survivors.len());

        if survivors.len() == 0 {
            println!("No words left. Check color inputs.");
            break;
        }

        if survivors.len() == 1 {
            println!("The answer is: {}", active_answers[survivors[0]]);
            break;
        }

        if survivors.len() <= 10 {
            let matches: Vec<String> = survivors
                .iter()
                .map(|&i| active_answers[i].clone())
                .collect();
            println!("Possible: {:?}", matches);
        }

        let suggestion = if survivors.len() == active_answers.len() {
            "SLATE".to_string()
        } else {
            calculate_best_guess(&all_guesses, &active_answers, &matrix, &survivors)
        };

        println!("Suggested: {}", suggestion.to_uppercase());

        println!("\nWhat word did you guess?");
        let mut g_in = String::new();
        io::stdin().read_line(&mut g_in).unwrap();
        let guess = g_in.trim().to_uppercase();

        println!("Green: g");
        println!("Yellow: y");
        println!("Gray: a");
        println!("Enter colors (g/y/a):");
        let mut c_in = String::new();
        io::stdin().read_line(&mut c_in).unwrap();
        let colors = c_in.trim().to_lowercase();

        let pattern_id = calculate_id(&colors);

        filter_words(
            &guess,
            pattern_id,
            &all_guesses,
            &active_answers,
            &matrix,
            &mut survivors,
        );
    }
}

fn calculate_id(colors: &str) -> u8 {
    let mut num = [0; 5];
    for (idx, i) in colors.chars().enumerate().take(5) {
        num[idx] = match i {
            'g' => 2,
            'y' => 1,
            _ => 0,
        };
    }
    let mut id = 0;
    let weights = [1, 3, 9, 27, 81];
    for i in 0..5 {
        id += num[i] * weights[i];
    }
    id as u8
}

fn filter_words(
    word: &str,
    id: u8,
    all_guesses: &[String],
    active_answers: &[String],
    matrix: &[u8],
    survivors: &mut Vec<usize>,
) {
    let guess_idx = all_guesses
        .iter()
        .position(|x| x.trim().to_uppercase() == word)
        .expect(&format!("Word '{}' not found in file", word));

    let row_len = active_answers.len();
    let row_start = guess_idx * row_len;

    survivors.retain(|&answer_idx| {
        let matrix_pos = row_start + answer_idx;
        matrix[matrix_pos] == id
    });
}

fn calculate_best_guess(
    all_words: &[String],
    active_words: &[String],
    matrix: &[u8],
    survivors: &[usize],
) -> String {
    let mut best_word = String::new();
    let mut max_entropy = -1.0;
    let row_len = active_words.len();

    for (guess_idx, guess_word) in all_words.iter().enumerate() {
        let mut counts = [0; 243];
        let row_start = guess_idx * row_len;

        for &answer_idx in survivors {
            let pid = matrix[row_start + answer_idx] as usize;
            counts[pid] += 1;
        }

        let mut entropy = 0.0;
        let total = survivors.len() as f64;
        for &count in counts.iter() {
            if count > 0 {
                let p = count as f64 / total;
                entropy += p * (1.0 / p).log2();
            }
        }

        if entropy > max_entropy {
            max_entropy = entropy;
            best_word = guess_word.clone();
        }
    }
    println!("Entropy: {:.2} bits", max_entropy);
    best_word
}
