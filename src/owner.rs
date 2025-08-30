use crate::pets::names::gen_random_name;
use crate::pets::{new};
use crate::{pets};
use pets::Pets;

pub struct Owner {
    pub name: String,
    pub pets: Vec<Box<dyn Pets>>,
}

impl Owner {
    pub fn new(name: &str) -> Self {
        Owner {
            name: name.to_string(),
            pets: vec![],
        }
    }

    pub fn from(pets: Vec<Box<dyn Pets>>) -> Self {
        Owner {
            pets,
            name: "TODO".to_string(),
        }
    }

    pub fn update(&mut self) {
        for pet in self.pets.iter_mut() {
            pet.update();
        }
    }

    pub fn add_pet(&mut self, name: Option<String>, pet_type: pets::PetTypes) {
        let name = name.unwrap_or_else(gen_random_name);
        let mut pet = new(&name, pet_type);
        println!("{}", pet.pet_stats_mut());
        self.pets.push(pet);
    }

    pub fn add_pet_by_ref(&mut self, new_pet: Box<dyn Pets>) {
        self.pets.push(new_pet);
    }

    pub fn feed_pet(&mut self, name: String) {
        for pet in self.pets.iter_mut() {
            if pet.pet_stats_mut().name == name {
                pet.feed();
            }
        }
    }

    pub fn clean_pet(&mut self, name: String) {
        for pet in self.pets.iter_mut() {
            if pet.pet_stats_mut().name == name {
                pet.clean();
            }
        }
    }

    pub fn train_pet(&mut self, name: String) {
        for pet in self.pets.iter_mut() {
            if pet.pet_stats_mut().name == name {
                pet.train();
            }
        }
    }

    pub fn play_with_pet(&mut self, name: String) {
        for pet in self.pets.iter_mut() {
            if pet.pet_stats_mut().name == name {
                pet.play();
            }
        }
    }

    pub fn has_pets(&self) -> bool {
        self.pets.len() > 0
    }

    pub fn get_pet_by_name(&mut self, name: &str) -> Option<&mut Box<dyn Pets>> {
        for pet in self.pets.iter_mut() {
            if pet.pet_stats_mut().name == name {
                return Some(pet);
            }
        }

        None
    }

    pub fn murder(&mut self, name: Option<String>) {
        match name {
            Some(name) => {
                for pet in self.pets.iter_mut() {
                    if pet.pet_stats_mut().name == name {
                        pet.pet_stats_mut().alive = false;
                    }
                }
            }
            None => {
                for pet in self.pets.iter_mut() {
                    pet.pet_stats_mut().alive = false;
                }
            }
        }
    }

    pub fn show_pet_stats(&mut self, name: Option<String>) {
        match name {
            Some(name) => {
                for pet in self.pets.iter_mut() {
                    if pet.pet_stats_mut().name == name {
                        println!("{}", pet.pet_stats_mut());
                    }
                }
            }

            None => {
                for pet in self.pets.iter_mut() {
                    println!("{}", pet.pet_stats_mut());
                }
            }
        }
    }

    // pub fn explore(&mut self, name: &str) {
    //     match self.get_pet_by_name(name) {
    //         Some(pet) => {
    //             let mut explore = true;
    //             let mut rng = rand::rng();
    //             let mut total_distance = 0;
    //             let mut pets_captured = 0;
    //             let stats = pet.pet_stats_mut();
    //             println!("You leave home to explore the surrounding area, you have brought {} \
    //             your pet {} for company", stats.name, stats.pet_type);
    //                     while explore {
    //                         let answer = ask_for_string("Choose your path (north/east/west/home): ", "home");
    //                         match answer.as_str() {
    //                             "home" => {
    //                                 explore = false;
    //                                 println!("You have returned home after exploring {} km, and capturing {} pets",
    //                                          total_distance, pets_captured);
    //                             },
    //
    //                             _ => {
    //                                 let distance_traveled = rng.random_range(0..10);
    //                                 let wild_encounter = rng.random();
    //                                 total_distance += distance_traveled;
    //                                 println!("you travel {} km {}", distance_traveled, answer);
    //
    //                                 if wild_encounter {
    //                                     let mut wild_pet = gen_random_pet();
    //                                     println!("You are attacked by a wild {}", wild_pet.pet_stats_mut());
    //                                     pet.battle(&mut wild_pet);
    //
    //                                     if !pet.alive() {
    //                                         println!("Your pet has been killed, and you have been injured\n a kind \
    //                         stranger rescues you, and you are returned home having traveled {} km,\
    //                          and capturing {} pets", total_distance, pets_captured);
    //                                         explore = false;
    //                                     } else {
    //                                         wild_pet.pet_stats_mut().alive = true;
    //                                         wild_pet.pet_stats_mut().health = 10;
    //
    //                                         let prompt = format!("Do you wish to capture {}",
    //                                                              wild_pet.pet_stats_mut().name);
    //                                         let capture = cli::ask_yes_or_no(&prompt);
    //                                         if capture {
    //                                             println!("Congratulations you have tamed {}",
    //                                                      wild_pet.pet_stats_mut().name);
    //                                             cli::rename_prompt(&mut wild_pet);
    //                                             self.add_pet_by_ref(wild_pet);
    //                                             pets_captured += 1;
    //                                         }
    //                                     }
    //                                 }
    //                             }
    //                         }
    //             }
    //
    //         }
    //         None => {
    //             println!("Pet {} not found", name);
    //         }
    //     }
    //
    // }
}
