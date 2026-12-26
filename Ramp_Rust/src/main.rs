#![cfg_attr(not(debug_assertions), windows_subsystem = "windows")]
mod app;
mod audio;
mod body;
mod controls;
mod data;
mod factory;
mod gui;
mod hud;
mod image;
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
mod web;
mod world;
#[cfg(test)]
mod tests;

fn main() { app::run(); }
