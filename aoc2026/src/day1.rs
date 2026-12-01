use std::fs;

pub fn main() {
    let _testfile = "inputs/1e.txt";
    let _file = "inputs/1.txt";

    // get input as string
    let file_contents = fs::read_to_string(_file).expect("cant read file");

    // create list of sorted ints from file contents
    let mut nums: Vec<i64> = Vec::new();

    for s in file_contents.split_whitespace() {
        nums.push(s.parse().expect("input was not able to be parsed"));
    }

    nums.sort();

    // count the nr of occurrances of each int and save them as key value pairs in a list
    let mut curr: i64 = nums[0];
    let mut counter = 0;
    let mut count_list: Vec<(i64, i32)> = vec![(curr, 1)];

    for n in nums {
        if n != curr {
            count_list.push((n, 1));
            curr = n;
            counter += 1;
            continue;
        }
        count_list[counter].1 += 1;
    }

    count_list.sort_by_key(|x| -x.1);

    // take top 3 and multiply together

    println!(
        "part 1: {}",
        count_list[0].0 * count_list[1].0 * count_list[2].0
    );
    count_list.sort_by_key(|x| x.1);
    println!(
        "part 2: {}",
        count_list[0].0 * count_list[1].0 * count_list[2].0
    );
}
