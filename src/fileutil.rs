use crate::owner::Owner;
use crate::pets::from;
use crate::pets::{PetStats, Pets};
use std::env;
use std::error::Error;
use std::fs::OpenOptions;
use std::fs::create_dir;
use std::io;
use std::io::Write;
use std::io::{BufRead, BufReader};
use std::path::PathBuf;

pub fn save(owner: &mut Owner) {
    match get_list_file_path() {
        Ok(path) => {
            match OpenOptions::new()
                .write(true)
                .create(true)
                .truncate(true)
                .open(path)
            {
                Ok(mut file) => {
                    let mut json = String::from("");
                    let iterator = owner.pets.iter_mut().peekable();
                    for pet in iterator {
                        let pet_stats = &pet.pet_stats_mut();
                        let stats_json = serde_json::to_string(pet_stats).expect("invalid json");
                        json.push_str(&stats_json);
                        json.push_str("\n");
                    }

                    if owner.has_pets() {
                        file.write_all(json.as_bytes())
                            .expect("Failed to save open ai chat to file");
                    }
                }
                Err(e) => {
                    println!("Error opening open ai chat file for save operation: {}", e);
                }
            };
        }

        Err(e) => {
            println!(
                "Error could not access open ai chat file path, or create data directory: {}",
                e
            )
        }
    };
}

pub fn load() -> Result<Owner, Box<dyn Error>> {
    let path = get_list_file_path()?;
    if path.exists() {
        let file = OpenOptions::new().read(true).open(path)?;
        let metadata = file.metadata()?;
        if metadata.len() != 0 {
            let mut pets: Vec<Box<dyn Pets>> = Vec::new();
            let reader = BufReader::new(file);
            for line in reader.lines() {
                let data: PetStats = serde_json::from_str(&line?).expect("invalid json");
                if data.alive {
                    pets.push(from(data));
                }
            }
            return Ok(Owner::from(pets));
        }
    }

    Err(From::from("file not found"))
}

fn get_list_file_path() -> io::Result<PathBuf> {
    let mut dir = env::current_exe()?;
    dir.pop();
    dir.push("data");

    if !dir.as_path().exists() {
        create_dir(dir.as_path())?;
    }

    dir.push("pets.json");
    Ok(dir)
}
