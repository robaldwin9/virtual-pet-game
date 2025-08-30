use crate::pets;
use clap::{Parser, Subcommand};
use std::io::stdin;

#[derive(Parser)]
#[command(version, about="virtual pet cli application", long_about = None)]
#[command(name = "pets")]
#[command(propagate_version = true)]
pub struct Args {
    #[command(subcommand)]
    pub command: Commands,
}

#[derive(Debug, Subcommand)]
pub enum Commands {
    #[command(
        arg_required_else_help = true,
        about = "Feed your pets, pet name is an optional arg"
    )]
    Feed { name: String },

    #[command(
        arg_required_else_help = true,
        about = "Train your pets, pet name is an optional arg"
    )]
    Train { name: String },

    #[command(
        arg_required_else_help = true,
        about = "Clean your pets, pet name is an optional arg"
    )]
    Clean { name: String },

    #[command(
        arg_required_else_help = true,
        about = "Use one of your pets to battle"
    )]
    Battle { name: String },

    #[command(about = "Display pet details, pet name is an optional arg")]
    Stats { name: Option<String> },

    #[command(about = "Choose 1-3 pets to adopt")]
    Adopt {},

    #[command(about = "Takes pets to the vet, name is an optional arg")]
    Vet { name: Option<String> },

    #[command(about = "Removes pets from the game, name is an optional arg")]
    Murder { name: Option<String> },

    #[command(about = "Play with your pet to keep it happy")]
    Play { name: String },

    #[command(about = "Explore the world with one of your pets")]
    Explore { name: String },
}

pub fn ask_yes_or_no(prompt: &str) -> bool {
    // Print the prompt and flush to ensure it appears immediately.
    println!("{} (yes/no): ", prompt);

    // Read the user's input.
    let mut input = String::new();

    match stdin().read_line(&mut input) {
        Ok(_) => match input.trim().to_lowercase().as_str() {
            "y" | "yes" => true,
            "n" | "no" => false,
            _ => false,
        },

        Err(e) => {
            println!("Error reading input: {}", e);
            false
        }
    }
}

pub fn ask_for_string(prompt: &str, default: &str) -> String {
    println!("{}", prompt);
    let mut input = String::new();
    match stdin().read_line(&mut input) {
        Ok(_) => input.trim().to_string(),
        Err(_) => String::from(default)
    }
}

pub fn rename_prompt(pet: &mut Box<dyn pets::Pets>) {
    let should_rename =
        ask_yes_or_no(format!("Do you wish to rename {}", &pet.pet_stats_mut().name).as_str());
    if should_rename {
        let new_name = ask_for_string("Provide your new pet name:", &pet.pet_stats_mut().name);
        let _ = &pet.change_name(new_name);
    }
}
