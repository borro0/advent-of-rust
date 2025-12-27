use std::fs::File;
use std::io::{BufRead, BufReader};

fn main() {
    println!("Hello World!");

    let instructions = read_lines_from_file("input/day1-1.txt");

    let initial_position = 50;

    let result = count_dial_at_zero_position(initial_position, instructions);

    println!("Found result: {}", result);
}

fn read_lines_from_file(path: &str) -> Vec<String> {
    let file = File::open(path).expect("Could not open file");
    let reader = BufReader::new(file);

    let lines: Vec<String> = reader
        .lines()
        .map(|l| l.expect("Could not parse line"))
        .collect();

    println!("Lines read: {}", lines.len());
    return lines;
}

fn count_dial_at_zero_position(initial_position: i32, instructions: Vec<String>) -> i32 {
    let mut dial_position = initial_position;
    let mut zero_counter = 0;

    for instruction in instructions.iter() {
        dial_position = apply_instruction_to_dial_position(dial_position, instruction);
        if dial_position == 0 {
            zero_counter += 1;
        }
    }

    return zero_counter;
}

fn apply_instruction_to_dial_position(dial_position: i32, instruction: &str) -> i32 {
    let mut rotation_direction_multiplier = 1;
    if instruction.starts_with("L") {
        rotation_direction_multiplier = -1;
    }

    let turn_positions_string = &instruction[1..];
    let turn_positions = turn_positions_string.parse::<i32>().unwrap();

    let result = dial_position + (turn_positions % 100) * rotation_direction_multiplier;

    if result >= 100 {
        return result - 100;
    } else if result < 0 {
        return result + 100;
    } else {
        return result;
    }
}

#[cfg(test)] // Only compiles when running 'cargo test'
mod tests {
    use super::*; // Import names from the outer scope

    #[test]
    fn test_dial() {
        assert_eq!(apply_instruction_to_dial_position(50, "R00"), 50);
        assert_eq!(apply_instruction_to_dial_position(50, "R1"), 51);
        assert_eq!(apply_instruction_to_dial_position(50, "R10"), 60);
        assert_eq!(apply_instruction_to_dial_position(95, "R10"), 05);

        assert_eq!(apply_instruction_to_dial_position(50, "L10"), 40);
        assert_eq!(apply_instruction_to_dial_position(99, "L99"), 0);
        assert_eq!(apply_instruction_to_dial_position(0, "L10"), 90);
        
        assert_eq!(apply_instruction_to_dial_position(50, "R200"), 50);
        assert_eq!(apply_instruction_to_dial_position(40, "L640"), 0);
    }

    #[test]
    fn test_zero_counter() {
        assert_eq!(count_dial_at_zero_position(50, vec!["R10".to_string()]), 0);
        assert_eq!(count_dial_at_zero_position(50, vec!["R50".to_string()]), 1);
        assert_eq!(
            count_dial_at_zero_position(
                50,
                vec!["R50".to_string(), "R50".to_string(), "L50".to_string()]
            ),
            2
        );
        assert_eq!(
            count_dial_at_zero_position(
                50,
                vec![
                    "L68".to_string(),
                    "L30".to_string(),
                    "R48".to_string(),
                    "L5".to_string(),
                    "R60".to_string(),
                    "L55".to_string(),
                    "L1".to_string(),
                    "L99".to_string(),
                    "R14".to_string(),
                    "L82".to_string(),
                ]
            ),
            3
        );
    }
}
