use clap::Parser;
mod cli;
use crate::cli::{ask_yes_or_no};
use crate::pets::{Pets, gen_random_pet, gen_random_pets, ascii};
use cli::Args;
use cli::Commands;
use owner::Owner;
use rand::Rng;
use std::io::stdin;
mod fileutil;
pub mod owner;
mod pets;
mod places;

fn main() {
    // Load game state from file, otherwise new file will be created
    match fileutil::load() {
        Ok(mut character) => {
            // Early exit
            if !character.has_pets() {
                adopt_pet(&mut character);
                fileutil::save(&mut character);
                std::process::exit(0);
            }

            // Update character state based on elapsed time
            character.update();

            // Parse/execute commands
            let args = Args::parse();
            match args.command {
                Commands::Feed { name } => {
                    character.feed_pet(name);
                    fileutil::save(&mut character)
                }
                Commands::Clean { name } => {
                    character.clean_pet(name);
                    fileutil::save(&mut character)
                }

                Commands::Train { name } => {
                    character.train_pet(name);
                    fileutil::save(&mut character)
                }

                Commands::Battle { name } => {
                    battle_pet(&mut character, &name);
                    fileutil::save(&mut character)
                }

                Commands::Stats { name } => {
                    character.show_pet_stats(name);
                    fileutil::save(&mut character)
                }

                Commands::Adopt {} => {
                    adopt_pet(&mut character);
                    fileutil::save(&mut character)
                }

                Commands::Murder { name } => {
                    character.murder(name);
                    fileutil::save(&mut character)
                }

                Commands::Vet { name } => {
                    vet_visit(&mut character, name);
                    fileutil::save(&mut character);
                }

                Commands::Play { name } => {
                    character.play_with_pet(name);
                    fileutil::save(&mut character);
                }

                Commands::Explore { name } => {
                    explore(&mut character, &name);
                    fileutil::save(&mut character);
                }
            }
        }
        Err(_) => {
            fileutil::save(&mut character_creation());
            std::process::exit(0)
        }
    }

    pub fn vet_visit(player: &mut Owner, name: Option<String>) {
        match name {
            Some(name) => match player.get_pet_by_name(&name) {
                Some(pet) => {
                    let stats = pet.pet_stats_mut();
                    if stats.health < 100 {
                        println!("Pet {} is healed from {} to {}", name, stats.health, 100);
                        stats.health = 100;
                    }
                }

                None => {
                    println!("Pet {} not found", name);
                }
            },
            None => {
                for pet in player.pets.iter_mut() {
                    let stats = pet.pet_stats_mut();
                    if stats.health < 100 {
                        println!(
                            "Pet {} is healed from {} to {}",
                            stats.name, stats.health, 100
                        );
                        stats.health = 100;
                    }
                }
            }
        }
    }
}

pub fn battle_pet(player: &mut Owner, name: &str) {
    match player.get_pet_by_name(name) {
        Some(pet) => {
            let mut battle_pets = gen_random_pets(3);
            for i in 0..3 {
                println!("{}. {}", i + 1, battle_pets[i].pet_stats_mut());
            }
            println!("You find several pets in the wild which to you wish to battle: (1-3)");

            // Read the user's input.
            let mut input = String::new();
            match stdin().read_line(&mut input) {
                Ok(_) => match input.trim().parse::<i32>() {
                    Ok(num) => match num {
                        1..=3 => {
                            let index: usize = num as usize - 1;
                            pet.battle(&mut battle_pets[index]);
                            if !battle_pets[index].alive() {
                                battle_pets[index].pet_stats_mut().alive = true;
                                battle_pets[index].pet_stats_mut().health = 1;
                                let prompt = format!(
                                    "Do you wish to capture {}",
                                    battle_pets[index].pet_stats_mut().name
                                );
                                let capture = cli::ask_yes_or_no(&prompt);
                                if capture {
                                    println!(
                                        "Congratulations after 32 kicks you have tamed {}",
                                        battle_pets[index].pet_stats_mut().name
                                    );
                                    cli::rename_prompt(&mut battle_pets[index]);
                                    player.add_pet_by_ref(battle_pets.remove(index));
                                }
                            }
                        }
                        _ => {
                            println!("Number entered was invalid");
                        }
                    },

                    Err(e) => {
                        println!("Error: {}", e);
                    }
                },

                Err(e) => {
                    println!("Error: {}", e);
                }
            }
        }

        None => {
            println!(
                "Pet {} not found, to battle you must use one of your pets",
                name
            );
        }
    }
}

pub fn adopt_pet(player: &mut Owner) {
    let mut adoption_pets = gen_random_pets(3);
    for i in 0..3 {
        println!("{}. {}", i + 1, adoption_pets[i].pet_stats_mut());
    }
    println!("Select a pet for adoption (1-3):");
    let mut input = String::new();
    match stdin().read_line(&mut input) {
        Ok(_) => match input.trim().parse::<i32>() {
            Ok(num) => match num {
                1..=3 => {
                    let index: usize = num as usize - 1;
                    cli::rename_prompt(&mut adoption_pets[index]);
                    println!(
                        "Congratulations you have adopted: {}",
                        &adoption_pets[index].pet_stats_mut().name
                    );
                    player.add_pet_by_ref(adoption_pets.remove(index));
                }

                _ => {
                    println!("Number entered was invalid");
                }
            },

            Err(e) => {
                println!("Error: {}", e);
            }
        },

        Err(e) => {
            println!("Error: {}", e);
        }
    }
}

pub fn character_creation() -> Owner {
    let mut player = Owner::new("default");

    println!("Please enter your user name: ");
    let mut character_name = String::new();
    stdin()
        .read_line(&mut character_name)
        .expect("Did not enter a correct string");
    if let Some('\n') = character_name.chars().next_back() {
        player = Owner::new(&String::from(character_name));
    } else if let Some('\r') = character_name.chars().next_back() {
        player = Owner::new(&String::from(character_name));
    }
    adopt_pet(&mut player);
    player
}

pub fn explore(player: &mut Owner, name: &str) {
    let mut captured: Vec<Box<dyn Pets>> = vec![];
    match player.get_pet_by_name(name) {
        Some(pet) => {
            let mut exploring = true;
            let mut rng = rand::rng();
            let mut total_distance = 0;
            let mut pets_captured = 0;

            let stats = pet.pet_stats_mut();
            println!("You leave home to explore the surrounding area, you have brought {} your pet \
             {} for company", stats.name, stats.pet_type);
            while exploring {
                if exploring {
                    let distance_traveled = rng.random_range(1..10);
                    let wild_encounter = rng.random();
                    total_distance += distance_traveled;

                    if wild_encounter {
                        println!("you travel km {}", distance_traveled);
                        let mut wild_pet = gen_random_pet();
                        let pet_type = wild_pet.pet_stats_mut().pet_type;
                        println!("You are attacked by a wild {}\n {}",
                                 pet_type, pet_type.to_ascii());
                        pet.battle(&mut wild_pet);
                        if pet.pet_stats_mut().alive {
                            wild_pet.pet_stats_mut().alive = true;
                            wild_pet.pet_stats_mut().health = 10;

                            let prompt = format!("Do you wish to capture\n {}", wild_pet.pet_stats_mut());
                            let capture = ask_yes_or_no(&prompt);
                            if capture {
                                println!(
                                    "Congratulations you have tamed {}",
                                    wild_pet.pet_stats_mut().name
                                );
                                cli::rename_prompt(&mut wild_pet);
                                pets_captured += 1;
                                captured.push(wild_pet);
                            }
                        } else {
                            exploring = false;
                            println!("{}", ascii::art::SKULL);
                            println!(
                                "Your pet has been killed, and you have been injured a kind \
                            stranger rescues you. You are returned home having traveled {} km,\
                              and capturing {} pets",
                                total_distance, pets_captured
                            );
                        }
                    } else {
                        let place = places::Places::random_location();
                        println!("you travel km {}", distance_traveled);
                        println!("you discover {}. {}.", place.name().to_lowercase(), place.description());
                    }
                } else {
                    println!(
                        "You have returned home after exploring {} km, and capturing {} pets",
                        total_distance, pets_captured
                    );
                }

                // Ask to continue journey if not ended early
                if exploring {
                    exploring = ask_yes_or_no("Continue your journey: ");
                }
            }
        },
        None => { println!("Pet {} not found", name); }
    }

    while !captured.is_empty() {
        player.add_pet_by_ref(captured.pop().unwrap());
    }
}
