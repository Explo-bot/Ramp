#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod audio;
mod body;
mod controls;
mod data;
mod cast;
mod detail;
mod dreams;
mod sets;
mod toys;
mod factory;
mod gait;
mod gui;
mod hud;
mod image;
mod maps;
mod math;
mod menu;
mod meshkit;
mod model;
mod net;
mod physics;
mod player;
mod props;
mod qr;
mod render;
mod scenery;
mod session;
mod stage;
mod web;
mod world;
#[cfg(test)]
mod explorer;
#[cfg(test)]
mod tests;

fn main() { app::run(); }
