use std::collections::HashMap;
use std::fs;
use std::io;

fn read_file(file_name: &str) -> io::Result<String> {
    return fs::read_to_string(file_name);
}

fn main() -> Result<(), Box<dyn std::error::Error>> {
    let content = read_file("input.txt")?;
    let ids: Vec<i32> = content.split("\n").filter_map(|x| x.parse().ok()).collect();

    let mut total: HashMap<i32, i32> = HashMap::new();

    for id in ids {
        if let Some(value) = total.get_mut(&id) {
            *value += 1;
        } else {
            total.insert(id, 0);
        }
    }

    let mut sorted: Vec<(i32, i32)> = total.into_iter().collect();
    sorted.sort_by(|a, b| b.1.cmp(&a.1));

    let top_3 = &sorted[..3];

    let mut result = 1;
    for (value, _) in top_3 {
        result *= value
    }

    println!("{:?}", result);

    return Ok(());
}
