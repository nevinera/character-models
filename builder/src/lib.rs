//! The builders that make this repo's people: their bodies and features, their armor and their
//! weapons, written as the model files in this repo. They're only for making the models. A game
//! reads the models, as WanderDelve does with `wanderdelve-models`, which these build on.

pub use wanderdelve_models::{
    assemble, bodies, clips, files, gltf, held, import, look, math, mesh, paint, posed, quat, rules, vary,
};

pub mod armor;
pub mod body;
pub mod export;
pub mod extras;
pub mod head;
pub mod people;
pub mod source;
pub mod toon;
pub mod trappings;
pub mod weapon_builder;

#[cfg(test)]
mod body_tests;
#[cfg(test)]
mod clips_tests;
#[cfg(test)]
mod export_tests;
#[cfg(test)]
mod people_tests;
#[cfg(test)]
mod testing;
#[cfg(test)]
mod toon_tests;
#[cfg(test)]
mod weapons_tests;
