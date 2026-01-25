pub fn run() {
    println!("Day 2");

    let result_part_1 = get_sum_of_invalid_ids(&get_input_part_1());

    println!("Result part 1 {result_part_1}");
}

fn is_valid_id(id: u64) -> bool {
    let id_string = id.to_string();
    if (id_string.len() % 2) == 0 {
        let mid_point = id_string.len() / 2;
        let part1 = &id_string[0..mid_point];
        let part2 = &id_string[mid_point..id_string.len()];
        return part1 != part2;
    } else {
        return true;
    }
}

fn get_invalid_ids(min: u64, max: u64) -> Vec<u64> {
    let mut result: Vec<u64> = Vec::new();
    for id in min..=max {
        if !is_valid_id(id) {
            result.push(id);
        }
    }

    return result;
}

fn get_invalid_ids_from_range(range: &str) -> Vec<u64> {
    let mut split_strings = range.split('-');
    let min: u64 = split_strings.next().unwrap().parse().unwrap();
    let max: u64 = split_strings.next().unwrap().parse().unwrap();

    return get_invalid_ids(min, max);
}

fn get_invalid_ids_from_multiple_ranges(ranges: &str) -> Vec<u64> {
    let mut result: Vec<u64> = Vec::new();
    for range in ranges.split(",") {
        result.extend(get_invalid_ids_from_range(range));
    }

    return result;
}

fn get_input_part_1() -> String {
    return "6161588270-6161664791,128091420-128157776,306-494,510-1079,10977-20613,64552-123011,33-46,28076-52796,371150-418737,691122-766624,115-221,7426210-7504719,819350-954677,7713444-7877541,63622006-63661895,1370-1981,538116-596342,5371-8580,8850407-8965070,156363-325896,47-86,452615-473272,2012-4265,73181182-73335464,1102265-1119187,3343315615-3343342551,8388258268-8388317065,632952-689504,3-22,988344-1007943".to_string();
}

fn get_sum_of_invalid_ids(ranges: &str) -> u64 {
    let ids = get_invalid_ids_from_multiple_ranges(ranges);
    return ids.iter().sum();
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn test_valid_id() {
        assert_eq!(is_valid_id(1), true);
        assert_eq!(is_valid_id(11), false);
        assert_eq!(is_valid_id(123123), false);
    }

    #[test]
    fn test_invalid_ids_in_range() {
        assert_eq!(get_invalid_ids(11, 22), vec![11, 22]);
        assert_eq!(get_invalid_ids(99, 115), vec![99]);
    }

    #[test]
    fn test_invalid_ids_in_range_from_string_range() {
        assert_eq!(get_invalid_ids_from_range("11-22"), vec![11, 22]);
    }

    #[test]
    fn test_invalid_ids_in_range_from_multiple_ranges() {
        assert_eq!(
            get_invalid_ids_from_multiple_ranges("11-22,99-115"),
            vec![11, 22, 99]
        );
    }

    #[test]
    fn test_sum_of_invalid_ids() {
        assert_eq!(get_sum_of_invalid_ids("11-22,99-115"), 132);
    }
}
