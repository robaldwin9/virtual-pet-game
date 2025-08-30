pub mod bird;
pub mod cat;
pub mod dog;
pub mod gerbil;
pub mod hamster;
pub mod lama;
pub mod lizard;
pub mod names;
pub mod rat;
pub mod rock;
pub mod snake;
pub mod whale;
pub mod ascii;

use crate::pets::bird::bird::Bird;
use crate::pets::cat::cat::Cat;
use crate::pets::dog::dog::Dog;
use crate::pets::gerbil::gerbil::Gerbil;
use crate::pets::hamster::hamster::Hamster;
use crate::pets::lama::lama::Lama;
use crate::pets::lizard::lizard::Lizard;
use crate::pets::names::gen_random_name;
use crate::pets::rat::rat::Rat;
use crate::pets::rock::rock::Rock;
use crate::pets::snake::snake::Snake;
use crate::pets::whale::whale::Whale;
use clap::ValueEnum;
use core::str::FromStr;
use rand::distr::Distribution;
use rand::distr::StandardUniform;
use rand::{Rng, rng};
use rand_distr::Standard;
use serde::{Deserialize, Serialize};
use std::fmt;
use std::thread::sleep;
use std::time::{Duration, SystemTime};

const SECONDS_IN_HOUR: u64 = 3600;

pub trait Pets {
    fn alive(&mut self) -> bool {
        self.pet_stats_mut().alive
    }

    fn feed(&mut self) {
        let stats = self.pet_stats_mut();

        if stats.happiness >= 100 {
            let new_hunger = subtract_u8s(stats.hunger, 12);
            println!(
                "You have fed {} your pet {} hunger has changed from {} to {}",
                stats.name, stats.pet_type, stats.hunger, new_hunger
            );
            stats.hunger = new_hunger;
            stats.timestamps.fed = SystemTime::now();
        } else {
            println!("{} refuses to eat", stats.name)
        }
    }
    fn clean(&mut self) {
        let stats = self.pet_stats_mut();
        let new_cleanliness = add_u8s(stats.cleanliness, 24);
        println!(
            "You have cleaned {} your pet {}, cleanliness has change from {} to {}",
            stats.name, stats.pet_type, stats.cleanliness, new_cleanliness
        );
        stats.cleanliness = new_cleanliness;
        stats.timestamps.cleaned = SystemTime::now();
    }
    fn train(&mut self) {
        let stats = self.pet_stats_mut();

        if stats.happiness >= 100 {
            let new_intelligence = add_u8s(stats.intelligence, 1);
            println!(
                "You have trained {} your pet {}, intelligence has changed from {} to {}",
                stats.name, stats.pet_type, stats.intelligence, new_intelligence
            );
            stats.intelligence = new_intelligence;
            stats.timestamps.train = SystemTime::now();
        } else {
            println!("{} is grumpy, and refuses to participate", stats.name);
        }
    }

    fn play(&mut self) {
        let stats = self.pet_stats_mut();
        let new_happiness = add_u8s(stats.happiness, 24);
        println!(
            "You have played with {} your pet {}, happiness has changed from {} to {}",
            stats.name, stats.pet_type, stats.happiness, new_happiness
        );
        stats.happiness = new_happiness;
        stats.timestamps.play = SystemTime::now();
    }

    fn battle(&mut self, opponent: &mut Box<dyn Pets>) {
        let stats = self.pet_stats_mut();
        let opponent_stats = opponent.pet_stats_mut();

        // Battle until health reduced to zero for either
        while stats.health > 0 && opponent_stats.health > 0 {
            // stats for first pet
            let pet_attack = calculate_attack_power(stats);
            let pet_dmg_mit = calculate_damage_mitigation(stats);

            // stats for opponent pet
            let opponent_attack = calculate_attack_power(opponent_stats);
            let opponent_dmg_mit = calculate_damage_mitigation(opponent_stats);
            if stats.speed > opponent_stats.speed {
                let damage = subtract_u8s(pet_attack, opponent_dmg_mit);
                let damage = if damage == 0 { 1 } else { damage };
                println!(
                    "{} has hit {} for {} hit points",
                    stats.name, opponent_stats.name, damage
                );
                opponent_stats.health = subtract_u8s(opponent_stats.health, damage);

                if opponent_stats.health > 0 {
                    let damage = subtract_u8s(opponent_attack, pet_dmg_mit);
                    let damage = if damage == 0 { 1 } else { damage };
                    println!(
                        "{} has hit {} for {} hit points",
                        opponent_stats.name, stats.name, damage
                    );
                    stats.health = subtract_u8s(stats.health, damage);
                }
            } else {
                let damage = subtract_u8s(opponent_attack, pet_dmg_mit);
                let damage = if damage == 0 { 1 } else { damage };
                println!(
                    "{} has hit {} for {} hit points",
                    opponent_stats.name, stats.name, damage
                );
                stats.health = subtract_u8s(stats.health, damage);

                if stats.health > 0 {
                    let damage = subtract_u8s(pet_attack, opponent_dmg_mit);
                    let damage = if damage == 0 { 1 } else { damage };
                    println!(
                        "{} has hit {} for {} hit points",
                        stats.name, opponent_stats.name, damage
                    );
                    opponent_stats.health = subtract_u8s(opponent_stats.health, damage);
                }
            }
            println!(
                "{}:{} {}:{}",
                stats.name, stats.health, opponent_stats.name, opponent_stats.health
            );
            sleep(Duration::from_millis(1000));
        }

        if stats.health == 0 {
            stats.alive = false;
            println!(
                "{} has lost the battle, {} had {} remaining hit points",
                stats.name, opponent_stats.name, opponent_stats.health
            );
        } else {
            opponent_stats.health = 0;
            opponent_stats.alive = false;
            println!(
                "{} has lost the battle, {} had {} remaining hit points",
                opponent_stats.name, stats.name, stats.health
            );
        }
    }

    fn change_name(&mut self, name: String) {
        let stats = self.pet_stats_mut();
        stats.name = name;
    }

    fn update(&mut self) {
        let penalty_seconds = SECONDS_IN_HOUR;
        let stats = self.pet_stats_mut();

        // Apply penalty for not feeding pet
        match SystemTime::now().duration_since(stats.timestamps.fed) {
            Ok(duration) => {
                if duration.as_secs() > penalty_seconds {
                    let hours = duration.as_secs() / penalty_seconds;
                    let penalty = hours * 10 - stats.penalties.hunger_p as u64;
                    let penalty = penalty as u8;
                    if penalty > 0 {
                        let adjusted_hunger = add_u8s(stats.hunger, penalty);
                        stats.penalties.hunger_p = penalty;
                        if hours > 24 {
                            println!(
                                "{} has not be fed in {} days, hunger has gone from {} to {}",
                                stats.name,
                                hours / 24,
                                stats.hunger,
                                adjusted_hunger
                            );
                        } else {
                            println!(
                                "{} has not be fed in {} hours, hunger has gone from {} to {}",
                                stats.name, hours, stats.hunger, adjusted_hunger
                            );
                        }
                        stats.hunger = adjusted_hunger;
                    }
                }
            }
            Err(e) => {
                println!("Error calculating time since {} fed {}", stats.name, e)
            }
        }

        // Apply penalty for not cleaning pet
        let penalty_clean = calculate_penalty(
            penalty_seconds,
            stats.timestamps.train,
            1,
            stats.penalties.intelligence_p,
        );
        if penalty_clean.penalty > 0 {
            stats.penalties.cleanliness_p = penalty_clean.penalty;
            let adjusted_cleanliness = subtract_u8s(stats.cleanliness, penalty_clean.penalty);

            if penalty_clean.occurrences > 24 {
                println!(
                    "{} has not been cleaned for {} days cleanliness has gone from {} to {}",
                    stats.name,
                    penalty_clean.occurrences / 24,
                    stats.cleanliness,
                    adjusted_cleanliness
                );
            } else {
                println!(
                    "{} has not been cleaned for {} hours cleanliness has gone from {} to {}",
                    stats.name, penalty_clean.occurrences, stats.cleanliness, adjusted_cleanliness
                );
            }

            stats.cleanliness = adjusted_cleanliness;
        }

        // Apply penalty for not training pet
        let penalty = calculate_penalty(
            penalty_seconds,
            stats.timestamps.train,
            1,
            stats.penalties.intelligence_p,
        );

        if penalty.penalty > 0 {
            stats.penalties.intelligence_p = penalty.penalty;
            let adjusted_intelligence = subtract_u8s(stats.intelligence, penalty.penalty);

            if penalty.occurrences > 24 {
                println!(
                    "{} has not been trained for {} days intelligence has gone from {} to {}",
                    stats.name,
                    penalty.occurrences / 24,
                    stats.intelligence,
                    adjusted_intelligence
                );
            } else {
                println!(
                    "{} has not been trained for {} hours intelligence has gone from {} to {}",
                    stats.name, penalty.occurrences, stats.intelligence, adjusted_intelligence
                );
            }

            stats.intelligence = adjusted_intelligence;
        }

        // Apply penalty for not playing with pet
        let penalty = calculate_penalty(
            penalty_seconds,
            stats.timestamps.play,
            1,
            stats.penalties.happiness_p,
        );

        if penalty.penalty > 0 {
            stats.penalties.happiness_p = penalty.penalty;
            let adjusted_happiness = subtract_u8s(stats.happiness, penalty.penalty);

            if penalty.occurrences > 24 {
                println!(
                    "{} has not been played with in {} days happiness has gone from {} to {}",
                    stats.name,
                    penalty.occurrences / 24,
                    stats.happiness,
                    adjusted_happiness
                );
            } else {
                println!(
                    "{} has not been played with in {} hours happiness has gone from {} to {}",
                    stats.name, penalty.occurrences, stats.intelligence, adjusted_happiness
                );
            }

            stats.happiness = adjusted_happiness;
        }

        // handle death
        if stats.hunger == 255 {
            stats.alive = false;
            println!("{} has died due to starvation", stats.name)
        }

        if stats.cleanliness == 255 {
            stats.alive = false;
            println!("{} has died due to cleanliness", stats.name)
        }
    }

    fn get_name(self) -> String;
    fn pet_stats_mut(&mut self) -> &mut PetStats;
    fn pet_stats(self) -> PetStats;
}

fn calculate_attack_power(stats: &mut PetStats) -> u8 {
    if stats.strength > stats.intelligence {
        stats.strength
    } else {
        stats.intelligence
    }
}

fn calculate_damage_mitigation(stats: &mut PetStats) -> u8 {
    stats.defense / 2
}

pub struct Penalty {
    penalty: u8,
    occurrences: u64,
}

pub fn calculate_penalty(
    penalty_period: u64,
    last_event_time: SystemTime,
    penalty_factor: u8,
    prev_applied_penalty: u8) -> Penalty {
    let mut penalty = Penalty {
        penalty: 0,
        occurrences: 0,
    };
    match SystemTime::now().duration_since(last_event_time) {
        Ok(duration) => {
            penalty.occurrences = duration.as_secs() / penalty_period;
            penalty.penalty =
                (penalty.occurrences * penalty_factor as u64 - prev_applied_penalty as u64) as u8;
        }

        Err(e) => {
            println!("Error calculating time since last_event for a pet {}", e);
        }
    }

    return penalty;
}

pub fn subtract_u8s(num1: u8, num2: u8) -> u8 {
    if num2 > num1 { 0 } else { num1 - num2 }
}

pub fn add_u8s(num1: u8, num2: u8) -> u8 {
    if u8::MAX - num1 < num2 {
        u8::MAX
    } else {
        num1 + num2
    }
}

#[derive(Deserialize, Serialize)]
pub struct PetStats {
    pub name: String,
    pub pet_type: PetTypes,
    pub health: u8,
    pub hunger: u8,
    pub speed: u8,
    pub strength: u8,
    pub happiness: u8,
    pub intelligence: u8,
    pub defense: u8,
    pub weight: u8,
    pub cleanliness: u8,
    pub iteration: u64,
    pub is_male: bool,
    pub battles_won: u64,
    pub alive: bool,
    pub bond: u8,
    pub timestamps: PetTimeStamps,
    pub penalties: PetPenalties,
}

impl Clone for PetStats {
    fn clone(&self) -> PetStats {
        PetStats {
            name: String::from(&self.name),
            pet_type: self.pet_type,
            health: self.health,
            hunger: self.hunger,
            speed: self.speed,
            strength: self.speed,
            intelligence: self.intelligence,
            defense: self.defense,
            weight: self.weight,
            cleanliness: self.cleanliness,
            iteration: self.iteration,
            battles_won: self.battles_won,
            alive: self.alive,
            bond: self.bond,
            happiness: self.happiness,
            timestamps: self.timestamps,
            penalties: self.penalties,
            is_male: self.is_male,
        }
    }
}
#[derive(Deserialize, Serialize, Copy, Clone)]
pub struct PetPenalties {
    pub hunger_p: u8,
    pub cleanliness_p: u8,
    pub intelligence_p: u8,
    pub defense_p: u8,
    pub weight_p: u8,
    pub happiness_p: u8,
}

impl PetPenalties {
    pub fn default() -> Self {
        PetPenalties {
            hunger_p: 0,
            cleanliness_p: 0,
            intelligence_p: 0,
            defense_p: 0,
            weight_p: 0,
            happiness_p: 0,
        }
    }
}

#[derive(Deserialize, Serialize, Copy, Clone)]
pub struct PetTimeStamps {
    pub creation: SystemTime,
    pub cleaned: SystemTime,
    pub fed: SystemTime,
    pub battle: SystemTime,
    pub train: SystemTime,
    pub play: SystemTime,
}

impl PetTimeStamps {
    pub fn default() -> Self {
        let now = SystemTime::now();
        PetTimeStamps {
            creation: now,
            cleaned: now,
            fed: now,
            battle: now,
            train: now,
            play: now,
        }
    }
}

impl PetStats {
    fn default() -> Self {
        PetStats {
            health: 100,
            strength: 0,
            speed: 0,
            pet_type: PetTypes::Cat,
            hunger: 0,
            name: String::from(""),
            iteration: 0,
            cleanliness: 100,
            timestamps: PetTimeStamps::default(),
            battles_won: 0,
            intelligence: 0,
            defense: 0,
            weight: 0,
            bond: 0,
            penalties: PetPenalties::default(),
            alive: true,
            happiness: 0,
            is_male: rng().random(),
        }
    }
}

impl fmt::Display for PetStats {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        let gender_string = if self.is_male { "Boy" } else { "Girl" };
        write!(
            f,
            "-------------------\n\
        Name         : {}\n\
        Type         : {}\n\
        Gender       : {}\n\
        Happiness    : {}\n\
        Health       : {}\n\
        Strength     : {}\n\
        Defense      : {}\n\
        Intelligence : {}\n\
        Weight       : {}\n\
        Cleanliness  : {}\n\
        Hunger       : {}\n",
            self.name,
            self.pet_type,
            gender_string,
            self.happiness,
            self.health,
            self.strength,
            self.defense,
            self.intelligence,
            self.weight,
            self.cleanliness,
            self.hunger
        )
    }
}

#[derive(ValueEnum, Copy, Clone, PartialEq, Eq, serde::Deserialize, serde::Serialize)]
pub enum PetTypes {
    Cat,
    Dog,
    Lama,
    Bird,
    Whale,
    Hamster,
    Gerbil,
    Rat,
    Snake,
    Lizard,
    Rock,
}

impl fmt::Debug for PetTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PetTypes::Cat => "Cat",
            PetTypes::Dog => "Dog",
            PetTypes::Lama => "Lama",
            PetTypes::Bird => "Bird",
            PetTypes::Whale => "Whale",
            PetTypes::Hamster => "Hamster",
            PetTypes::Gerbil => "Gerbil",
            PetTypes::Rat => "Rat",
            PetTypes::Snake => "Snake",
            PetTypes::Lizard => "Lizard",
            PetTypes::Rock => "Rock",
        })
    }
}

impl PetTypes {

pub fn to_ascii(self) -> &'static str {
    match self {
        PetTypes::Cat => ascii::art::CAT,
        PetTypes::Dog => ascii::art::DOG,
        PetTypes::Lama => ascii::art::LAMA,
        PetTypes::Bird => ascii::art::BIRD,
        PetTypes::Whale => ascii::art::WHALE,
        PetTypes::Hamster => ascii::art::HAMSTER,
        PetTypes::Gerbil => ascii::art::GERBIL,
        PetTypes::Rat => ascii::art::RAT,
        PetTypes::Snake => ascii::art::SNAKE,
        PetTypes::Lizard => ascii::art::LIZARD,
        PetTypes::Rock => ascii::art::ROCK
    }
}

}

impl fmt::Display for PetTypes {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        f.write_str(match self {
            PetTypes::Cat => "Cat",
            PetTypes::Dog => "Dog",
            PetTypes::Lama => "Lama",
            PetTypes::Bird => "Bird",
            PetTypes::Whale => "Whale",
            PetTypes::Hamster => "Hamster",
            PetTypes::Gerbil => "Gerbil",
            PetTypes::Rat => "Rat",
            PetTypes::Snake => "Snake",
            PetTypes::Lizard => "Lizard",
            PetTypes::Rock => "Rock",
        })
    }
}

impl FromStr for PetTypes {
    type Err = ();
    fn from_str(s: &str) -> Result<Self, ()> {
        match s {
            "Cat" => Ok(PetTypes::Cat),
            "Dog" => Ok(PetTypes::Dog),
            "Lama" => Ok(PetTypes::Lama),
            "Bird" => Ok(PetTypes::Bird),
            "Whale" => Ok(PetTypes::Whale),
            "Hamster" => Ok(PetTypes::Hamster),
            "Gerbil" => Ok(PetTypes::Gerbil),
            "Rat" => Ok(PetTypes::Rat),
            "Snake" => Ok(PetTypes::Snake),
            "Lizard" => Ok(PetTypes::Lizard),
            "Rock" => Ok(PetTypes::Rock),
            _ => Err(()),
        }
    }
}

impl Distribution<PetTypes> for Standard {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> PetTypes {
        match rng.random_range(0..10) {
            0 => PetTypes::Cat,
            1 => PetTypes::Dog,
            2 => PetTypes::Lama,
            3 => PetTypes::Bird,
            4 => PetTypes::Whale,
            5 => PetTypes::Hamster,
            6 => PetTypes::Gerbil,
            7 => PetTypes::Rat,
            8 => PetTypes::Snake,
            9 => PetTypes::Lizard,
            _ => PetTypes::Rock,
        }
    }
}

impl Distribution<PetTypes> for StandardUniform {
    fn sample<R: Rng + ?Sized>(&self, rng: &mut R) -> PetTypes {
        rng.random()
    }
}

pub fn new(name: &str, pet_type: PetTypes) -> Box<dyn Pets> {
    match pet_type {
        PetTypes::Cat => Box::new(Cat::new(name)),
        PetTypes::Dog => Box::new(Dog::new(name)),
        PetTypes::Lama => Box::new(Lama::new(name)),
        PetTypes::Bird => Box::new(Bird::new(name)),
        PetTypes::Whale => Box::new(Whale::new(name)),
        PetTypes::Hamster => Box::new(Hamster::new(name)),
        PetTypes::Gerbil => Box::new(Gerbil::new(name)),
        PetTypes::Rat => Box::new(Rat::new(name)),
        PetTypes::Snake => Box::new(Snake::new(name)),
        PetTypes::Lizard => Box::new(Lizard::new(name)),
        PetTypes::Rock => Box::new(Rock::new(name)),
    }
}

pub fn gen_random_pet() -> Box<dyn Pets> {
    new(&gen_random_name(), rand::rng().sample(Standard))
}

pub fn gen_random_pets(count: u8) -> Vec<Box<dyn Pets>> {
    let mut pets = Vec::new();
    for _ in 0..count {
        pets.push(gen_random_pet());
    }
    pets
}

pub fn from(stats: PetStats) -> Box<dyn Pets> {
    match stats.pet_type {
        PetTypes::Cat => Box::new(Cat::from(stats)),
        PetTypes::Dog => Box::new(Dog::from(stats)),
        PetTypes::Lama => Box::new(Lama::from(stats)),
        PetTypes::Bird => Box::new(Bird::from(stats)),
        PetTypes::Whale => Box::new(Whale::from(stats)),
        PetTypes::Hamster => Box::new(Hamster::from(stats)),
        PetTypes::Gerbil => Box::new(Gerbil::from(stats)),
        PetTypes::Rat => Box::new(Rat::from(stats)),
        PetTypes::Snake => Box::new(Snake::from(stats)),
        PetTypes::Lizard => Box::new(Lizard::from(stats)),
        PetTypes::Rock => Box::new(Rock::from(stats)),
    }
}
