use std::{
    fmt, fs,
    path::{Path, PathBuf},
};

use serde::{Deserialize, Serialize};

use crate::contact::RateLimiter;

/// Shared application state injected into Axum handlers via `State<Arc<AppState>>`.
#[derive(Debug)]
pub struct AppState {
    pub portfolio: PortfolioData,
    pub rate_limiter: RateLimiter,
}

/// Top-level portfolio data loaded from `content/portfolio.toml`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct PortfolioData {
    pub home_nav: NavConfig,
    pub detail_nav: NavConfig,
    pub tech_stack_nav: NavConfig,
    pub stats: Vec<Stat>,
    pub experiences: Vec<TimelineEntry>,
    pub education: TimelineEntry,
    pub projects: Vec<ProjectCard>,
    pub tech_marquee_rows: Vec<TechMarqueeRow>,
    pub certifications: Vec<Certification>,
    pub project_details: Vec<ProjectDetail>,
    pub tech_categories: Vec<TechCategory>,
}

impl PortfolioData {
    /// Looks up a project detail page by its URL slug.
    #[must_use]
    pub fn find_project_detail(&self, slug: &str) -> Option<&ProjectDetail> {
        self.project_details
            .iter()
            .find(|project| project.slug == slug)
    }
}

/// Errors that can occur when reading or parsing the portfolio data file.
#[derive(Debug)]
pub enum DataLoadError {
    Io {
        path: PathBuf,
        source: std::io::Error,
    },
    Parse {
        path: PathBuf,
        source: Box<toml::de::Error>,
    },
}

impl fmt::Display for DataLoadError {
    fn fmt(&self, f: &mut fmt::Formatter<'_>) -> fmt::Result {
        match self {
            Self::Io { path, source } => {
                write!(
                    f,
                    "failed to read portfolio data file '{}': {source}",
                    path.display()
                )
            }
            Self::Parse { path, source } => {
                write!(
                    f,
                    "failed to parse TOML in portfolio data file '{}': {source}",
                    path.display()
                )
            }
        }
    }
}

impl std::error::Error for DataLoadError {
    fn source(&self) -> Option<&(dyn std::error::Error + 'static)> {
        match self {
            Self::Io { source, .. } => Some(source),
            Self::Parse { source, .. } => Some(source.as_ref()),
        }
    }
}

/// Loads and deserializes [`PortfolioData`] from a TOML file on disk.
///
/// # Errors
///
/// Returns [`DataLoadError::Io`] if the file cannot be read, or [`DataLoadError::Parse`]
/// if its contents are not valid portfolio TOML.
pub fn load_portfolio(path: impl AsRef<Path>) -> Result<PortfolioData, DataLoadError> {
    let path = path.as_ref();
    let raw = fs::read_to_string(path).map_err(|source| DataLoadError::Io {
        path: path.to_path_buf(),
        source,
    })?;
    parse_portfolio(&raw, path)
}

/// Loads the default portfolio data embedded in the binary at compile time.
///
/// # Errors
///
/// Returns [`DataLoadError::Parse`] if the embedded TOML is invalid.
pub fn load_embedded_portfolio() -> Result<PortfolioData, DataLoadError> {
    parse_portfolio(
        include_str!("../content/portfolio.toml"),
        Path::new("content/portfolio.toml"),
    )
}

fn parse_portfolio(raw: &str, path: &Path) -> Result<PortfolioData, DataLoadError> {
    toml::from_str(raw).map_err(|source| DataLoadError::Parse {
        path: path.to_path_buf(),
        source: Box::new(source),
    })
}

/// A single link inside the top navigation bar.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NavLink {
    pub label: String,
    pub href: String,
}

/// Shared top-bar navigation configuration passed to `base.html`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct NavConfig {
    pub brand_href: String,
    pub brand_label: String,
    pub links: Vec<NavLink>,
}

/// A highlighted metric card in the hero section.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Stat {
    pub value: String,
    pub suffix: Option<String>,
    pub label: String,
}

/// A work experience or education entry rendered in `.timeline-entry`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TimelineEntry {
    pub period: String,
    pub title: String,
    pub company: String,
    pub meta: String,
    pub description: Option<String>,
    #[serde(default)]
    pub logo: Option<String>,
}

/// Selects the bespoke CSS/SVG artwork rendered inside a project card.
#[derive(Debug, Clone, Copy, PartialEq, Eq, Deserialize, Serialize)]
#[serde(rename_all = "snake_case")]
pub enum ProjectArtwork {
    Han12,
    Omada,
    BracketForge,
    CoffeeShop,
    Upcoming,
}

/// A project summary card displayed on the home page.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProjectCard {
    pub title: String,
    pub role: String,
    pub description: String,
    pub tags: Vec<String>,
    pub link_label: String,
    pub link_href: String,
    #[serde(default)]
    pub external: bool,
    #[serde(skip_serializing_if = "Option::is_none")]
    pub card_class: Option<String>,
    pub artwork: ProjectArtwork,
}

/// A technology badge with its SVG icon filename under `/static/assets/technology-logos/`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TechItem {
    pub name: String,
    pub icon: String,
}

/// One scrolling row in the home page technology marquee.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TechMarqueeRow {
    #[serde(default)]
    pub reversed: bool,
    pub items: Vec<TechItem>,
}

/// A professional certification card.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Certification {
    pub year: String,
    pub title: String,
    pub issuer: String,
    #[serde(default)]
    pub credential_url: Option<String>,
    #[serde(default)]
    pub certificate_page: Option<String>,
    #[serde(default)]
    pub credential_file: Option<String>,
}

/// One screenshot slide inside a project detail slideshow.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct Slide {
    pub image: String,
    pub alt: String,
    pub caption: String,
    pub summary: String,
}

/// Full data for a project detail slideshow page.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct ProjectDetail {
    pub slug: String,
    pub title: String,
    pub summary: String,
    pub tags: Vec<String>,
    pub slideshow_aria_label: String,
    pub note: String,
    pub slides: Vec<Slide>,
}

/// A grouped category of technologies displayed on `/tech-stack`.
#[derive(Debug, Clone, Deserialize, Serialize)]
pub struct TechCategory {
    pub id: String,
    pub title: String,
    pub items: Vec<TechItem>,
}
