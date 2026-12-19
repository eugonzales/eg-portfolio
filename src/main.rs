mod contact;
mod data;
mod error;
mod routes;
mod templates;

use std::{net::SocketAddr, sync::Arc};

use axum::{
    Router,
    response::Redirect,
    routing::{get, post},
};
use tokio::net::TcpListener;

use crate::{
    contact::RateLimiter,
    data::{AppState, load_embedded_portfolio, load_portfolio},
};

fn build_app(state: Arc<AppState>) -> Router {
    Router::new()
        .route("/", get(routes::home))
        .route("/contact", post(routes::submit_contact_form))
        .route("/projects/{slug}", get(routes::project_detail))
        .route("/tech-stack", get(routes::tech_stack))
        .route("/api/projects", get(routes::api_projects))
        .route("/api/projects/{slug}", get(routes::api_project_detail))
        .route("/api/contact", post(routes::api_contact))
        .route("/index.html", get(|| async { Redirect::permanent("/") }))
        .route(
            "/han12.html",
            get(|| async { Redirect::permanent("/projects/han12") }),
        )
        .route(
            "/omada.html",
            get(|| async { Redirect::permanent("/projects/omada") }),
        )
        .route(
            "/tech-stack.html",
            get(|| async { Redirect::permanent("/tech-stack") }),
        )
        .route("/static/{*path}", get(routes::static_file))
        .with_state(state)
}

#[tokio::main]
async fn main() {
    let portfolio = std::env::var("PORTFOLIO_DATA_PATH")
        .map_or_else(|_| load_embedded_portfolio(), |path| load_portfolio(path))
        .unwrap_or_else(|err| {
            eprintln!("Startup error: {err}");
            std::process::exit(1);
        });
    let state = Arc::new(AppState {
        portfolio,
        rate_limiter: RateLimiter::default(),
    });

    let host = std::env::var("HOST").unwrap_or_else(|_| "127.0.0.1".to_string());
    let port = std::env::var("PORT").unwrap_or_else(|_| "3000".to_string());
    let addr = format!("{host}:{port}");

    let listener = TcpListener::bind(&addr)
        .await
        .unwrap_or_else(|err| panic!("failed to bind {addr}: {err}"));

    println!("Listening on http://{addr}");
    axum::serve(
        listener,
        build_app(state).into_make_service_with_connect_info::<SocketAddr>(),
    )
    .await
    .expect("server exited with error");
}

#[cfg(test)]
mod tests {
    use std::{
        net::{IpAddr, Ipv4Addr},
        sync::Arc,
        time::{Duration, Instant},
    };

    use askama::Template;

    use crate::{
        contact::{ContactFormView, ContactSubmission, RateLimiter},
        data::{AppState, DataLoadError, load_embedded_portfolio, load_portfolio},
        templates::{IndexTemplate, ProjectDetailTemplate, TechStackTemplate},
    };

    fn test_state() -> Arc<AppState> {
        let portfolio = load_embedded_portfolio().expect("embedded portfolio data should load");
        Arc::new(AppState {
            portfolio,
            rate_limiter: RateLimiter::default(),
        })
    }

    #[test]
    fn loads_portfolio_toml_and_rejects_missing_file() {
        let state = test_state();
        let from_file =
            load_portfolio("content/portfolio.toml").expect("portfolio TOML should load");
        assert_eq!(from_file.projects.len(), 5);
        assert_eq!(state.portfolio.experiences.len(), 3);
        assert_eq!(state.portfolio.projects.len(), 5);
        assert_eq!(state.portfolio.project_details.len(), 2);
        assert_eq!(state.portfolio.tech_categories.len(), 8);

        let missing = load_portfolio("content/does-not-exist.toml");
        assert!(matches!(missing, Err(DataLoadError::Io { .. })));
    }

    #[test]
    fn loads_default_portfolio_from_embedded_data() {
        let portfolio = load_embedded_portfolio().expect("embedded portfolio data should load");
        assert_eq!(portfolio.projects.len(), 5);
        assert_eq!(portfolio.project_details.len(), 2);
    }

    #[test]
    fn renders_home_template_with_all_sections() {
        let state = test_state();
        let portfolio = &state.portfolio;
        let contact = ContactFormView::default();

        let html = IndexTemplate {
            nav: &portfolio.home_nav,
            stats: &portfolio.stats,
            experiences: &portfolio.experiences,
            projects: &portfolio.projects,
            tech_marquee_rows: &portfolio.tech_marquee_rows,
            certifications: &portfolio.certifications,
            education: &portfolio.education,
            contact: &contact,
        }
        .render()
        .expect("index template should render");

        assert!(html.contains("Eugene Gonzales"));
        assert!(html.contains("/static/assets/Eugene-Gonzales-Resume.pdf?v=2"));
        assert!(html.contains("Chat Support &#38; Website Administrator"));
        assert!(html.contains("4</strong><p>Featured Projects</p>"));
        assert!(html.contains("SQLite"));
        assert!(html.contains("2026</time>"));
        assert!(
            html.contains("Web Developer | n8n AI Automation | Website Admin &amp; Tech Support")
        );
        assert!(html.contains("/static/styles.css?v=30"));
        assert!(html.contains("/static/script.js?v=8"));
        assert!(html.contains("mia-kape-poster.png?v=1"));
        assert!(html.contains("/projects/han12"));
        assert!(html.contains("/projects/omada"));
        assert!(html.contains("/tech-stack"));
        assert!(html.contains("Computer Systems Servicing NC II"));
        assert!(html.contains("credential-view-button"));
        assert!(html.contains("View official certificate"));
        assert!(html.contains("theme-toggle"));
        assert!(html.contains("eugene-formal-profile.png?v=1"));
        assert!(html.contains("alt=\"Eugene Gonzales in formal attire\""));
        assert!(!html.contains("identity-reveal.png"));
        assert!(!html.contains("Hover to reveal"));
        assert!(!html.contains("tesda-digital-skills-passport.png"));
        assert!(!html.contains("tesda-computer-systems-servicing-nc-ii-qr.png"));
        assert!(html.contains("Verify on TESDA Passport"));
        assert!(html.contains("computer-systems-servicing-nc-ii.opencert"));
        assert!(html.contains("pagadian-capitol-college-logo.png?v=2"));
        assert!(html.contains("id=\"contact-form\""));
    }

    #[test]
    fn renders_known_project_details_and_rejects_unknown_slug() {
        let state = test_state();
        let portfolio = &state.portfolio;

        for (slug, expected_title, expected_slides) in [
            ("han12", "Han12 Study Hub", "1 of 6"),
            ("omada", "Omada Network Setup", "1 of 4"),
        ] {
            let project = portfolio
                .find_project_detail(slug)
                .expect("known slug must exist");
            let html = ProjectDetailTemplate {
                nav: &portfolio.detail_nav,
                project,
            }
            .render()
            .expect("project detail template should render");

            assert!(html.contains(expected_title));
            assert!(html.contains(expected_slides));
            assert!(html.contains("/static/script.js?v=8"));
        }

        assert!(portfolio.find_project_detail("unknown").is_none());
    }

    #[test]
    fn renders_tech_stack_template_without_script_tag() {
        let state = test_state();
        let portfolio = &state.portfolio;

        let html = TechStackTemplate {
            nav: &portfolio.tech_stack_nav,
            categories: &portfolio.tech_categories,
        }
        .render()
        .expect("tech stack template should render");

        assert!(html.contains("Full Tech Stack"));
        assert!(
            html.contains("Frontend &#38; Web"),
            "unexpected HTML: {html}"
        );
        assert!(html.contains("IT Support &#38; Networking"));
        assert!(!html.contains("/static/script.js"));
    }

    #[test]
    fn validates_contact_submission_fields() {
        let valid = ContactSubmission {
            name: "  Alex Rivera  ".to_string(),
            email: "  alex@example.com ".to_string(),
            message: "  Interested in collaborating on an Axum project.  ".to_string(),
        }
        .validate()
        .expect("valid submission should pass");
        assert_eq!(valid.name, "Alex Rivera");
        assert_eq!(valid.email, "alex@example.com");

        let invalid = ContactSubmission {
            name: "A".to_string(),
            email: "not-an-email".to_string(),
            message: "short".to_string(),
        }
        .validate()
        .expect_err("invalid submission should fail");
        assert!(invalid.name.is_some());
        assert!(invalid.email.is_some());
        assert!(invalid.message.is_some());
    }

    #[test]
    fn rate_limiter_blocks_bursts_and_recovers_after_window() {
        let limiter = RateLimiter::new(2, Duration::from_secs(60));
        let ip = IpAddr::V4(Ipv4Addr::new(203, 0, 113, 10));
        let start = Instant::now();

        assert!(limiter.check_and_record_at(ip, start).is_ok());
        assert!(
            limiter
                .check_and_record_at(ip, start + Duration::from_secs(5))
                .is_ok()
        );

        let blocked = limiter
            .check_and_record_at(ip, start + Duration::from_secs(10))
            .expect_err("third request inside window should be blocked");
        assert_eq!(blocked.retry_after_secs, 50);

        assert!(
            limiter
                .check_and_record_at(ip, start + Duration::from_secs(61))
                .is_ok()
        );
    }

    async fn get_response(path: &str) -> axum::response::Response {
        use axum::{body::Body, http::Request};
        use tower::ServiceExt;

        let request = Request::builder()
            .uri(path)
            .body(Body::empty())
            .expect("request builder should succeed");

        super::build_app(test_state())
            .oneshot(request)
            .await
            .expect("router should be infallible")
    }

    #[tokio::test]
    async fn serves_pages_redirects_static_files_and_404() {
        use axum::http::{StatusCode, header};

        for path in [
            "/",
            "/projects/han12",
            "/projects/omada",
            "/tech-stack",
            "/static/styles.css",
            "/static/script.js",
            "/static/assets/Eugene-Gonzales-Resume.pdf",
            "/static/assets/eugene-formal-profile.png",
            "/static/assets/pagadian-capitol-college-logo.png",
            "/static/assets/computer-systems-servicing-nc-ii.opencert",
            "/static/assets/mia-kape-poster.png",
        ] {
            let response = get_response(path).await;
            assert_eq!(
                response.status(),
                StatusCode::OK,
                "unexpected status for {path}"
            );
        }

        let not_found = get_response("/projects/unknown").await;
        assert_eq!(not_found.status(), StatusCode::NOT_FOUND);

        for (legacy, target) in [
            ("/index.html", "/"),
            ("/han12.html", "/projects/han12"),
            ("/omada.html", "/projects/omada"),
            ("/tech-stack.html", "/tech-stack"),
        ] {
            let redirect = get_response(legacy).await;
            assert_eq!(redirect.status(), StatusCode::PERMANENT_REDIRECT);
            assert_eq!(
                redirect
                    .headers()
                    .get(header::LOCATION)
                    .and_then(|v| v.to_str().ok()),
                Some(target),
            );
        }
    }

    #[tokio::test]
    async fn embedded_static_files_have_content_type_and_cache_headers() {
        use axum::http::{StatusCode, header};

        for (path, expected_content_type) in [
            ("/static/styles.css", "text/css"),
            ("/static/assets/eugene-formal-profile.png", "image/png"),
            ("/static/assets/mia-kape-poster.png", "image/png"),
            ("/static/assets/technology-logos/rust.svg", "image/svg+xml"),
            (
                "/static/assets/Eugene-Gonzales-Resume.pdf",
                "application/pdf",
            ),
        ] {
            let response = get_response(path).await;
            assert_eq!(response.status(), StatusCode::OK);
            assert_eq!(
                response
                    .headers()
                    .get(header::CONTENT_TYPE)
                    .and_then(|value| value.to_str().ok()),
                Some(expected_content_type),
            );
            assert_eq!(
                response
                    .headers()
                    .get(header::CACHE_CONTROL)
                    .and_then(|value| value.to_str().ok()),
                Some("public, max-age=86400"),
            );
        }

        let missing = get_response("/static/assets/not-found.svg").await;
        assert_eq!(missing.status(), StatusCode::NOT_FOUND);

        let removed_qr =
            get_response("/static/assets/tesda-computer-systems-servicing-nc-ii-qr.png").await;
        assert_eq!(removed_qr.status(), StatusCode::NOT_FOUND);

        let removed_certificate =
            get_response("/static/assets/tesda-computer-systems-servicing-nc-ii.png").await;
        assert_eq!(removed_certificate.status(), StatusCode::NOT_FOUND);

        let removed_certificate_image =
            get_response("/static/assets/tesda-digital-skills-passport.png").await;
        assert_eq!(removed_certificate_image.status(), StatusCode::NOT_FOUND);
    }

    #[tokio::test]
    async fn api_projects_returns_json_list_detail_and_404() {
        use axum::{
            body::to_bytes,
            http::{StatusCode, header},
        };
        use serde_json::Value;

        let list_res = get_response("/api/projects").await;
        assert_eq!(list_res.status(), StatusCode::OK);
        assert_eq!(
            list_res
                .headers()
                .get(header::CONTENT_TYPE)
                .and_then(|v| v.to_str().ok()),
            Some("application/json"),
        );

        let list_bytes = to_bytes(list_res.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let list_json: Value = serde_json::from_slice(&list_bytes).expect("valid JSON");
        assert_eq!(list_json["count"], 5);
        assert_eq!(list_json["projects"][0]["title"], "Han12 Study Hub");
        assert_eq!(list_json["projects"][0]["artwork"], "han12");

        let detail_res = get_response("/api/projects/han12").await;
        assert_eq!(detail_res.status(), StatusCode::OK);
        let detail_bytes = to_bytes(detail_res.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let detail_json: Value = serde_json::from_slice(&detail_bytes).expect("valid JSON");
        assert_eq!(detail_json["slug"], "han12");
        assert_eq!(detail_json["slides"].as_array().map(Vec::len), Some(6));

        let missing_res = get_response("/api/projects/unknown").await;
        assert_eq!(missing_res.status(), StatusCode::NOT_FOUND);
        let missing_bytes = to_bytes(missing_res.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let missing_json: Value = serde_json::from_slice(&missing_bytes).expect("valid JSON");
        assert_eq!(missing_json["error"], "project 'unknown' not found");
    }

    #[tokio::test]
    async fn api_contact_validates_and_rate_limits() {
        use axum::{
            body::{Body, to_bytes},
            http::{Method, Request, StatusCode, header},
        };
        use serde_json::{Value, json};
        use tower::ServiceExt;

        let app = super::build_app(test_state());

        let invalid_req = Request::builder()
            .method(Method::POST)
            .uri("/api/contact")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(
                json!({ "name": "", "email": "bad", "message": "hi" }).to_string(),
            ))
            .expect("request builder should succeed");

        let invalid_res = app
            .clone()
            .oneshot(invalid_req)
            .await
            .expect("router should be infallible");
        assert_eq!(invalid_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let invalid_bytes = to_bytes(invalid_res.into_body(), usize::MAX)
            .await
            .expect("body should read");
        let invalid_json: Value = serde_json::from_slice(&invalid_bytes).expect("valid JSON");
        assert_eq!(invalid_json["fields"]["name"], "Please enter your name.");
        assert_eq!(
            invalid_json["fields"]["email"],
            "Please enter a valid email address."
        );
        assert_eq!(
            invalid_json["fields"]["message"],
            "Message must be at least 10 characters."
        );

        let valid_payload = json!({
            "name": "Eugene Tester",
            "email": "tester@example.com",
            "message": "Testing valid contact submission and rate limiting."
        })
        .to_string();

        for attempt in 0..3 {
            let req = Request::builder()
                .method(Method::POST)
                .uri("/api/contact")
                .header(header::CONTENT_TYPE, "application/json")
                .body(Body::from(valid_payload.clone()))
                .expect("request builder should succeed");

            let res = app
                .clone()
                .oneshot(req)
                .await
                .expect("router should be infallible");
            assert_eq!(
                res.status(),
                StatusCode::OK,
                "attempt {attempt} should succeed"
            );
        }

        let limited_req = Request::builder()
            .method(Method::POST)
            .uri("/api/contact")
            .header(header::CONTENT_TYPE, "application/json")
            .body(Body::from(valid_payload))
            .expect("request builder should succeed");

        let limited_res = app
            .oneshot(limited_req)
            .await
            .expect("router should be infallible");
        assert_eq!(limited_res.status(), StatusCode::TOO_MANY_REQUESTS);
        assert!(limited_res.headers().contains_key(header::RETRY_AFTER));
    }

    #[tokio::test]
    async fn html_contact_form_renders_validation_errors_and_success() {
        use axum::{
            body::{Body, to_bytes},
            http::{Method, Request, StatusCode, header},
        };
        use tower::ServiceExt;

        let app = super::build_app(test_state());

        let invalid_req = Request::builder()
            .method(Method::POST)
            .uri("/contact")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from("name=A&email=bad&message=short"))
            .expect("request builder should succeed");

        let invalid_res = app
            .clone()
            .oneshot(invalid_req)
            .await
            .expect("router should be infallible");
        assert_eq!(invalid_res.status(), StatusCode::UNPROCESSABLE_ENTITY);

        let invalid_html = String::from_utf8(
            to_bytes(invalid_res.into_body(), usize::MAX)
                .await
                .expect("body should read")
                .to_vec(),
        )
        .expect("utf-8 html");
        assert!(invalid_html.contains("Name must be at least 2 characters."));
        assert!(invalid_html.contains("Please enter a valid email address."));

        let valid_req = Request::builder()
            .method(Method::POST)
            .uri("/contact")
            .header(header::CONTENT_TYPE, "application/x-www-form-urlencoded")
            .body(Body::from(
                "name=Sam+Cruz&email=sam%40example.com&message=Hello+from+the+HTML+contact+form.",
            ))
            .expect("request builder should succeed");

        let valid_res = app
            .oneshot(valid_req)
            .await
            .expect("router should be infallible");
        assert_eq!(valid_res.status(), StatusCode::OK);
        let valid_html = String::from_utf8(
            to_bytes(valid_res.into_body(), usize::MAX)
                .await
                .expect("body should read")
                .to_vec(),
        )
        .expect("utf-8 html");
        assert!(valid_html.contains("Thanks for reaching out!"));
    }
}
