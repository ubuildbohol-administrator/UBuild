//! UBuild API. Handlers stay thin: input validation lives in `validation`, transactional rules in
//! PostgreSQL functions (`supabase/migrations`), and everything in between in `services`.
pub mod auth;
pub mod cache;
pub mod config;
pub mod db;
pub mod errors;
pub mod handlers;
pub mod jobs;
pub mod middleware;
pub mod models;
pub mod routes;
pub mod services;
pub mod state;
pub mod validation;
