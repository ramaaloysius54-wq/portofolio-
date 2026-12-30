use serde::{Deserialize, Serialize};
use std::collections::BTreeMap;

#[derive(Serialize, Deserialize)]
pub struct Links {
    pub name: String,
    pub domain: String,
    pub title: String,
    pub specialties: String,
    pub github: String,
    pub sites: Vec<Site>,
}

#[derive(Serialize, Deserialize)]
pub struct Site {
    pub url: String,
    pub domain: String,
    pub context: String,
}

#[derive(Serialize, Deserialize)]
pub struct Skill {
    pub area: String,
    pub tools: Vec<String>,
    pub operation: String,
    pub check: String,
}

#[derive(Serialize, Deserialize)]
pub struct Experience {
    pub company: String,
    pub period: String,
    pub role: String,
    pub scope: String,
    pub tools: String,
    pub tradeoff: Option<String>,
    pub result: String,
    pub media: String,
}

#[derive(Serialize, Deserialize)]
pub enum Status {
    Production,
    Internal,
    Lab,
    Archived,
}

#[derive(Serialize, Deserialize)]
pub struct Project {
    pub slug: String,
    pub name: String,
    pub category: String,
    pub status: Status,
    pub stack: Vec<String>,
    pub problem: String,
    pub implementation: String,
    pub tradeoff: String,
    pub verify: Vec<String>,
    pub artifact: String,
    pub media: Vec<String>,
    pub external: Option<String>,
    pub note: String,
    #[serde(default)]
    pub role_pending: bool,
}

#[derive(Serialize, Deserialize)]
pub struct Media {
    pub id: String,
    pub r#type: String,
    pub src: Option<String>,
    pub width: u32,
    pub height: u32,
    pub alt: String,
    pub caption: String,
}

#[derive(Serialize)]
pub struct Catalog {
    pub links: Links,
    pub skills: Vec<Skill>,
    pub experience: Vec<Experience>,
    pub projects: Vec<Project>,
    pub media: BTreeMap<String, Media>,
}

#[derive(Debug, Deserialize)]
#[serde(deny_unknown_fields)]
pub struct Inquiry {
    pub name: String,
    pub email: String,
    pub message: String,
}
