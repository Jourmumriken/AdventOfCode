use std::fs;

pub fn main() {
    let _testfile = "inputs/2e.txt";
    let _file = "inputs/2.txt";

    // get input as string
    let file_contents = fs::read_to_string(_file).expect("cant read file");

    // starting position and variable for total distance
    let mut pos: char = 'r';
    let mut total_dist: u64 = 0;
    let mut count = [0; 6]; // [o,y,g,b,v,r]

    // for each instruction add the calculated distance and reset position to new position
    for inst in file_contents.trim().chars() {
        total_dist += dist(pos, inst) as u64;
        pos = inst;
        match inst {
            'o' => count[0] += 1,
            'y' => count[1] += 1,
            'g' => count[2] += 1,
            'b' => count[3] += 1,
            'v' => count[4] += 1,
            'r' => count[5] += 1,
            _ => panic!("File contents had non instruction in it"),
        }
    }

    pos = 'r';
    let mut max_instructions: String = String::new();
    while count.iter().sum::<u64>() > 0 {
        let mut foo = (waypoint_to_val(pos) - 1) % 6; // fucking, sure, nice types dumbass
        // if this breaks you've done something stupid anyway
        loop {
            if count[(foo % 6).abs() as usize] > 0 {
                max_instructions.push(val_to_waypoint((foo % 6).abs()));
                count[(foo % 6).abs() as usize] -= 1;
                pos = val_to_waypoint((foo % 6).abs());
                break;
            }

            foo = foo - 1;
        }
    }

    println!("part 1: {total_dist}");

    pos = 'r';
    total_dist = 0;
    for inst in max_instructions.trim().chars() {
        total_dist += dist(pos, inst) as u64;
        pos = inst;
    }

    // print result
    println!("part 2: {total_dist}");
}

fn val_to_waypoint(val: i64) -> char {
    match val {
        0 => 'o',
        1 => 'y',
        2 => 'g',
        3 => 'b',
        4 => 'v',
        5 => 'r',
        _ => panic!("Value didn't correspond to a waypoint"),
    }
}

fn waypoint_to_val(waypoint: char) -> i64 {
    match waypoint {
        'o' => 1,
        'y' => 2,
        'g' => 3,
        'b' => 4,
        'v' => 5,
        'r' => 6,
        _ => panic!("Waypoint was not able to be matched"),
    }
}

fn dist(pos: char, inst: char) -> i64 {
    if pos == inst {
        return 6;
    }
    match pos {
        'r' => waypoint_to_val(inst) as i64,
        'o' => (waypoint_to_val(inst) + 5) % 6,
        'y' => (waypoint_to_val(inst) + 4) % 6,
        'g' => (waypoint_to_val(inst) + 3) % 6,
        'b' => (waypoint_to_val(inst) + 2) % 6,
        'v' => (waypoint_to_val(inst) + 1) % 6,
        _ => panic!("pos not a waypoint char"),
    }
}
