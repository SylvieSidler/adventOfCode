use std::collections::HashMap;
use std::fs::File;
use std::io::Read;
use std::error::Error;
use std::fs;

// this is absolutely not optimized but oh well it's the first day 
pub fn first_part(file_path:&str) -> Result<u32, Box<dyn Error>> {
    let mut file = File::open(file_path)?;
    let mut contents = String::new();
    file.read_to_string(&mut contents)?;
    let container_id_list: Vec<u32> = contents
        .lines()
        .map(str::parse)
        .collect::<Result<_, _>>()?;
    // println!("{:?}", container_id_list);

    let mut apprearances = HashMap::new();
    for &container_id in &container_id_list {
        if let Some(occurence) = apprearances.get(&container_id) {
            apprearances.insert(container_id, occurence + 1);
        } else {
            apprearances.insert(container_id, 1);
        }
    }

    let mut by_value: Vec<_> = apprearances.iter().collect();
    by_value.sort_by(|a, b| b.1.cmp(a.1).then(a.0.cmp(b.0)));
    // println!("{:?}", by_value);

    let mut sorted_ids = [0,0,0];
    for i in 0..3 {
        sorted_ids[i]=*by_value[i].0;
    }
    // println!("{sorted_ids:?}");

    let result:u32 = sorted_ids[0]*sorted_ids[1]*sorted_ids[2];

    return Ok(result);
}

// Identify the three least common IDs in the list
// Using optimization from Claude 
// In the example day1-short, the three least common IDs are 45, 78, and 55; these multiply together to produce 193050.
pub fn second_part(file_path:&str) -> Result<u64, Box<dyn Error>> {
    let contents = fs::read_to_string(file_path)?;

    // Comptage en un seul passage, accès unique grâce à `entry`
    let mut counts: HashMap<u64, u32> = HashMap::new();
    for line in contents.lines() {
        let container_id: u64 = line.trim().parse()?;
        *counts.entry(container_id).or_insert(0) += 1;
    }
    // println!("{:?}", counts);

    // Sélection du top 3 sans tri complet.
    // (nombre, id) : l'ordre des tuples compare d'abord le nombre.
    let mut top = [(u32::MAX, u64::MAX); 3];
    for (&id, &count) in &counts {
        let candidate = (count, id);
        if candidate < top[2] {
            top[2] = candidate;
            // remonte le candidat à sa place (tableau de taille 3)
            if top[2] < top[1] {
                top.swap(1, 2);
            }
            if top[1] < top[0] {
                top.swap(0, 1);
            }
        }
    }
    // println!("{:?}", top);

    let ids = top.map(|(_, id)| id);
    let result:u64 = ids.iter().product::<u64>();
    return Ok(result);
}