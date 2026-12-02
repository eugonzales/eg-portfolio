use std::{
    net::{IpAddr, Ipv4Addr, SocketAddr},
    sync::Arc,
};

use axum::{
    Form, Json,
    extract::{ConnectInfo, Extension, Path, State},
    http::{HeaderValue, StatusCode, header},
    response::{IntoResponse, Response},
};
use rust_embed::RustEmbed;
use serde::Serialize;

#[derive(RustEmbed)]
#[folder = "public/static/"]
struct StaticAssets;

use crate::{
    contact::{ContactFormView, ContactSubmission},
    data::{AppState, ProjectCard, ProjectDetail},
    error::AppError,
    templates::{
        IndexTemplate, ProjectDetailTemplate, TechStackTemplate, render_template,
        render_template_with_status,
    },
};

/// JSON payload returned by `GET /api/projects`.
#[derive(Serialize)]
pub struct ProjectsApiResponse {
    pub count: usize,
    pub projects: Vec<ProjectCard>,
}

/// JSON payload returned by `POST /api/contact`.
#[derive(Serialize)]
pub struct ContactApiResponse {
    pub ok: bool,
    pub message: String,
}

/// Serves a compile-time embedded file from `/static/{path}`.
pub async fn static_file(Path(path): Path<String>) -> Response {
    let Some(asset) = StaticAssets::get(&path) else {
        return StatusCode::NOT_FOUND.into_response();
    };

    let content_type = mime_guess::from_path(&path)
        .first_or_octet_stream()
        .to_string();
    let mut response = Response::new(axum::body::Body::from(asset.data.into_owned()));
    response.headers_mut().insert(
        header::CONTENT_TYPE,
        HeaderValue::from_str(&content_type).expect("mime_guess returns valid MIME types"),
    );
    response.headers_mut().insert(
        header::CACHE_CONTROL,
        HeaderValue::from_static("public, max-age=86400"),
    );
    response
}

fn client_ip(connect_info: Option<Extension<ConnectInfo<SocketAddr>>>) -> IpAddr {
    connect_info.map_or(
        IpAddr::V4(Ipv4Addr::LOCALHOST),
        |Extension(ConnectInfo(addr))| addr.ip(),
    )
}

fn render_home_with_contact(
    state: &AppState,
    status: StatusCode,
    contact: &ContactFormView,
) -> Result<Response, AppError> {
    let portfolio = &state.portfolio;
    render_template_with_status(
        status,
        &IndexTemplate {
            nav: &portfolio.home_nav,
            stats: &portfolio.stats,
            experiences: &portfolio.experiences,
            projects: &portfolio.projects,
            tech_marquee_rows: &portfolio.tech_marquee_rows,
            certifications: &portfolio.certifications,
            education: &portfolio.education,
            contact,
        },
    )
}

/// Serves the portfolio home page (`/`).
pub async fn home(State(state): State<Arc<AppState>>) -> Result<Response, AppError> {
    render_home_with_contact(&state, StatusCode::OK, &ContactFormView::default())
}

/// Serves a project slideshow page (`/projects/{slug}`) or returns `404 Not Found`.
pub async fn project_detail(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Result<Response, AppError> {
    let portfolio = &state.portfolio;
    let project = portfolio
        .find_project_detail(&slug)
        .ok_or(AppError::HtmlNotFound)?;
    render_template(&ProjectDetailTemplate {
        nav: &portfolio.detail_nav,
        project,
    })
}

/// Serves the categorized full tech stack page (`/tech-stack`).
pub async fn tech_stack(State(state): State<Arc<AppState>>) -> Result<Response, AppError> {
    let portfolio = &state.portfolio;
    render_template(&TechStackTemplate {
        nav: &portfolio.tech_stack_nav,
        categories: &portfolio.tech_categories,
    })
}

/// Returns all portfolio project summaries as JSON (`GET /api/projects`).
pub async fn api_projects(State(state): State<Arc<AppState>>) -> Json<ProjectsApiResponse> {
    let projects = state.portfolio.projects.clone();
    Json(ProjectsApiResponse {
        count: projects.len(),
        projects,
    })
}

/// Returns a single project detail slideshow by slug as JSON (`GET /api/projects/{slug}`).
pub async fn api_project_detail(
    State(state): State<Arc<AppState>>,
    Path(slug): Path<String>,
) -> Result<Json<ProjectDetail>, AppError> {
    let project = state
        .portfolio
        .find_project_detail(&slug)
        .cloned()
        .ok_or_else(|| AppError::ApiNotFound(format!("project '{slug}' not found")))?;
    Ok(Json(project))
}

/// Validates, rate-limits, and accepts JSON contact submissions (`POST /api/contact`).
pub async fn api_contact(
    State(state): State<Arc<AppState>>,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    Json(submission): Json<ContactSubmission>,
) -> Result<Json<ContactApiResponse>, AppError> {
    let validated = submission.validate()?;
    let ip = client_ip(connect_info);

    state
        .rate_limiter
        .check_and_record(ip)
        .map_err(|limit| AppError::RateLimited {
            retry_after_secs: limit.retry_after_secs,
        })?;

    println!(
        "Contact inquiry received from {} <{}> ({} chars)",
        validated.name,
        validated.email,
        validated.message.chars().count()
    );

    Ok(Json(ContactApiResponse {
        ok: true,
        message: "Thanks for reaching out! Your message has been received.".to_string(),
    }))
}

/// Handles progressive-enhancement HTML form submissions (`POST /contact`).
pub async fn submit_contact_form(
    State(state): State<Arc<AppState>>,
    connect_info: Option<Extension<ConnectInfo<SocketAddr>>>,
    Form(submission): Form<ContactSubmission>,
) -> Result<Response, AppError> {
    let ip = client_ip(connect_info);

    let validated = match submission.validate() {
        Ok(validated) => validated,
        Err(errors) => {
            let view = ContactFormView {
                name: submission.name,
                email: submission.email,
                message: submission.message,
                errors,
                status_message: Some(
                    "Please fix the highlighted fields and try again.".to_string(),
                ),
                is_success: false,
            };
            return render_home_with_contact(&state, StatusCode::UNPROCESSABLE_ENTITY, &view);
        }
    };

    if let Err(limit) = state.rate_limiter.check_and_record(ip) {
        let view = ContactFormView {
            name: submission.name,
            email: submission.email,
            message: submission.message,
            status_message: Some(format!(
                "Too many messages sent. Please wait {} seconds before trying again.",
                limit.retry_after_secs
            )),
            is_success: false,
            ..ContactFormView::default()
        };
        let mut response = render_home_with_contact(&state, StatusCode::TOO_MANY_REQUESTS, &view)?;
        if let Ok(value) = HeaderValue::from_str(&limit.retry_after_secs.to_string()) {
            response.headers_mut().insert(header::RETRY_AFTER, value);
        }
        return Ok(response);
    }

    println!(
        "Contact inquiry received from {} <{}> ({} chars)",
        validated.name,
        validated.email,
        validated.message.chars().count()
    );

    let view = ContactFormView {
        status_message: Some(
            "Thanks for reaching out! Your message has been received.".to_string(),
        ),
        is_success: true,
        ..ContactFormView::default()
    };
    render_home_with_contact(&state, StatusCode::OK, &view).map(IntoResponse::into_response)
}
