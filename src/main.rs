use std::fs::File;
use std::io::{BufRead, BufReader};
use std::result;

fn main() {
    println!("Hello World!");

    let instructions = read_lines_from_file("input/day1-1.txt");

    let initial_position = 50;

    let result = count_dial_at_zero_position(initial_position, &instructions);

    println!("Found result count dial at zero: {}", result);

    let zero_passing_result = count_zero_passing(initial_position, &instructions);

    println!("Found result zero passing: {zero_passing_result}");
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

fn count_zero_passing(initial_position: i32, instructions: &Vec<String>) -> i32 {
    let mut state = ZeroPassingState {
        position: initial_position,
        zero_counter: 0,
    };

    for instruction in instructions.iter() {
        state = count_dial_passing_zero(&state, instruction);
    }

    return state.zero_counter;
}

fn count_dial_at_zero_position(initial_position: i32, instructions: &Vec<String>) -> i32 {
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

#[derive(PartialEq, Eq, Debug)]
struct ZeroPassingState {
    position: i32,
    zero_counter: i32,
}

fn count_dial_passing_zero(state: &ZeroPassingState, instruction: &str) -> ZeroPassingState {
    let mut rotation_direction_multiplier = 1;
    if instruction.starts_with("L") {
        rotation_direction_multiplier = -1;
    }

    let turn_positions_string = &instruction[1..];
    let turn_positions = turn_positions_string.parse::<i32>().unwrap();

    let mut number_of_round_trips = turn_positions / 100;

    let start_position = state.position;

    let mut result_position =
        state.position + (turn_positions % 100) * rotation_direction_multiplier;

    if result_position >= 100 {
        result_position -= 100;
        number_of_round_trips += 1;
    } else if result_position < 0 {
        result_position += 100;
        if start_position != 0 {
            number_of_round_trips += 1;
        }
    } else if result_position == 0 {
        number_of_round_trips += 1;
    }

    return ZeroPassingState {
        position: result_position,
        zero_counter: state.zero_counter + number_of_round_trips,
    };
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
        assert_eq!(count_dial_at_zero_position(50, &vec!["R10".to_string()]), 0);
        assert_eq!(count_dial_at_zero_position(50, &vec!["R50".to_string()]), 1);
        assert_eq!(
            count_dial_at_zero_position(
                50,
                &vec!["R50".to_string(), "R50".to_string(), "L50".to_string()]
            ),
            2
        );
        assert_eq!(
            count_dial_at_zero_position(
                50,
                &vec![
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

    #[test]
    fn test_passing_zero_counter() {
        assert_eq!(
            count_dial_passing_zero(
                &ZeroPassingState {
                    position: 50,
                    zero_counter: 0
                },
                "R150"
            ),
            ZeroPassingState {
                position: 0,
                zero_counter: 2
            }
        );
        assert_eq!(
            count_dial_passing_zero(
                &ZeroPassingState {
                    position: 50,
                    zero_counter: 0
                },
                "R10"
            ),
            ZeroPassingState {
                position: 60,
                zero_counter: 0
            }
        );
    }

    #[test]
    fn test_passing_zero_counter_example() {
        assert_eq!(
            count_zero_passing(
                50,
                &vec![
                    "L68".to_string(),
                    "L30".to_string(),
                    "R48".to_string(),
                    "L5".to_string(),
                    "R60".to_string(),
                    "L55".to_string(),
                    "L1".to_string(),
                    "L99".to_string(),
                    "R14".to_string(),
                    "L82".to_string()
                ]
            ),
            6
        );
    }

    #[test]
    fn test_turning_left_from_zero() {
        assert_eq!(count_zero_passing(0, &vec!["L5".to_string(),]), 0);
    }
}
