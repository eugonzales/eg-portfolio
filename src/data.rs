/// A single link inside the top navigation bar.
pub struct NavLink {
    pub label: &'static str,
    pub href: &'static str,
}

/// Shared top-bar navigation configuration passed to `base.html`.
pub struct NavConfig {
    pub brand_href: &'static str,
    pub brand_label: &'static str,
    pub links: &'static [NavLink],
}

/// A highlighted metric card in the hero section.
pub struct Stat {
    pub value: &'static str,
    pub suffix: Option<&'static str>,
    pub label: &'static str,
}

/// A work experience or education entry rendered in `.timeline-entry`.
pub struct TimelineEntry {
    pub period: &'static str,
    pub title: &'static str,
    pub company: &'static str,
    pub meta: &'static str,
    pub description: Option<&'static str>,
}

/// Selects the bespoke CSS/SVG artwork rendered inside a project card.
pub enum ProjectArtwork {
    Han12,
    Omada,
    BracketForge,
    CoffeeShop,
    Upcoming,
}

/// A project summary card displayed on the home page.
pub struct ProjectCard {
    pub title: &'static str,
    pub role: &'static str,
    pub description: &'static str,
    pub tags: &'static [&'static str],
    pub link_label: &'static str,
    pub link_href: &'static str,
    pub external: bool,
    pub card_class: Option<&'static str>,
    pub artwork: ProjectArtwork,
}

/// A technology badge with its SVG icon filename under `/static/assets/technology-logos/`.
pub struct TechItem {
    pub name: &'static str,
    pub icon: &'static str,
}

/// One scrolling row in the home page technology marquee.
pub struct TechMarqueeRow {
    pub reversed: bool,
    pub items: &'static [TechItem],
}

/// A professional certification card.
pub struct Certification {
    pub year: &'static str,
    pub title: &'static str,
    pub issuer: &'static str,
}

/// One screenshot slide inside a project detail slideshow.
pub struct Slide {
    pub image: &'static str,
    pub alt: &'static str,
    pub caption: &'static str,
    pub summary: &'static str,
}

/// Full data for a project detail slideshow page.
pub struct ProjectDetail {
    pub slug: &'static str,
    pub title: &'static str,
    pub summary: &'static str,
    pub tags: &'static [&'static str],
    pub slideshow_aria_label: &'static str,
    pub note: &'static str,
    pub slides: &'static [Slide],
}

/// A grouped category of technologies displayed on `/tech-stack`.
pub struct TechCategory {
    pub id: &'static str,
    pub title: &'static str,
    pub items: &'static [TechItem],
}

pub const HOME_NAV: NavConfig = NavConfig {
    brand_href: "#",
    brand_label: "Home",
    links: &[
        NavLink {
            label: "Projects",
            href: "#projects",
        },
        NavLink {
            label: "Experience",
            href: "#experience",
        },
        NavLink {
            label: "Highlights",
            href: "#highlights",
        },
        NavLink {
            label: "Community",
            href: "#community",
        },
    ],
};

pub const STATS: &[Stat] = &[
    Stat {
        value: "3",
        suffix: Some("+"),
        label: "Professional Roles",
    },
    Stat {
        value: "10",
        suffix: Some("+"),
        label: "Full-Stack Systems Built",
    },
    Stat {
        value: "Remote",
        suffix: None,
        label: "Philippines Based",
    },
];

pub const EXPERIENCES: &[TimelineEntry] = &[
    TimelineEntry {
        period: "Mar 2026 – Jul 2026",
        title: "IT Intern",
        company: "Bureau of Local Government Finance",
        meta: "Pagadian City · On-site · Internship",
        description: Some(
            "Supported office computers, printers, and software; assisted with network checks, equipment setup, and IT records.",
        ),
    },
    TimelineEntry {
        period: "Apr 2026 – Jun 2026",
        title: "Freelance Web Developer",
        company: "Han12 Study Hub",
        meta: "Remote · Cagayan de Oro",
        description: Some(
            "Built a session booking and management system with separate admin and customer panels, then packaged it as a Windows desktop app.",
        ),
    },
    TimelineEntry {
        period: "Apr 2022 – Sep 2025",
        title: "Customer Support & Website Tester",
        company: "Hai English Training and Assessment Center",
        meta: "Remote · Contract periods: Apr 2022–Nov 2024, Feb–Sep 2025",
        description: Some(
            "Handled student inquiries, maintained website content, and followed up on issues with the appropriate staff.",
        ),
    },
];

pub const EDUCATION: TimelineEntry = TimelineEntry {
    period: "2026",
    title: "Bachelor of Science in Information Technology",
    company: "Pagadian Capitol College Inc.",
    meta: "Pagadian City, Philippines",
    description: None,
};

pub const PROJECTS: &[ProjectCard] = &[
    ProjectCard {
        title: "Han12 Study Hub",
        role: "Full-Stack Developer",
        description: "Wi-Fi study session booking and management with admin and customer panels, session timers, and a Windows desktop installer.",
        tags: &["Node.js", "Express", "TypeScript", "Electron"],
        link_label: "VIEW APP SLIDESHOW",
        link_href: "/projects/han12",
        external: false,
        card_class: None,
        artwork: ProjectArtwork::Han12,
    },
    ProjectCard {
        title: "Omada Network Setup",
        role: "Network Configuration",
        description: "Hands-on router and Wi-Fi configuration using TP-Link Omada Controller.",
        tags: &["Networking", "Wi-Fi", "Omada"],
        link_label: "VIEW NETWORK SLIDESHOW",
        link_href: "/projects/omada",
        external: false,
        card_class: None,
        artwork: ProjectArtwork::Omada,
    },
    ProjectCard {
        title: "BracketForge",
        role: "Tournament Bracket Builder",
        description: "Create, manage, and visualize tournament brackets for schools, gaming events, clubs, and local competitions.",
        tags: &["Tournaments", "Brackets", "Web App"],
        link_label: "OPEN LIVE APP",
        link_href: "https://tournament-bracket-yuj.vercel.app/",
        external: true,
        card_class: None,
        artwork: ProjectArtwork::BracketForge,
    },
    ProjectCard {
        title: "mia.kape Coffee Shop",
        role: "Coffee Shop Website",
        description: "A neighborhood coffee shop site with an interactive menu, brand story, location details, and pickup-order links.",
        tags: &["Coffee Shop", "Menu", "Vercel"],
        link_label: "VISIT LIVE SITE",
        link_href: "https://coffee-shop-olive-tau.vercel.app/",
        external: true,
        card_class: None,
        artwork: ProjectArtwork::CoffeeShop,
    },
    ProjectCard {
        title: "More Systems",
        role: "Case studies coming soon",
        description: "I’m preparing more project details to share here. Get in touch to learn about my other full-stack work.",
        tags: &["Web Apps", "Automation", "IT"],
        link_label: "GET IN TOUCH",
        link_href: "mailto:eugenepamz@gmail.com",
        external: false,
        card_class: Some("upcoming-card"),
        artwork: ProjectArtwork::Upcoming,
    },
];

pub const TECH_MARQUEE_ROWS: &[TechMarqueeRow] = &[
    TechMarqueeRow {
        reversed: false,
        items: &[
            TechItem {
                name: "HTML",
                icon: "html5.svg",
            },
            TechItem {
                name: "CSS",
                icon: "css3.svg",
            },
            TechItem {
                name: "JavaScript",
                icon: "javascript.svg",
            },
            TechItem {
                name: "TypeScript",
                icon: "typescript.svg",
            },
            TechItem {
                name: "Tailwind CSS",
                icon: "tailwindcss.svg",
            },
            TechItem {
                name: "Vite",
                icon: "vite.svg",
            },
            TechItem {
                name: "Figma",
                icon: "figma.svg",
            },
            TechItem {
                name: "Canva",
                icon: "canva.svg",
            },
            TechItem {
                name: "CapCut",
                icon: "capcut.svg",
            },
            TechItem {
                name: "Excel",
                icon: "microsoftexcel.svg",
            },
            TechItem {
                name: "SEO Optimization",
                icon: "seo.svg",
            },
            TechItem {
                name: "Google Analytics",
                icon: "googleanalytics.svg",
            },
            TechItem {
                name: "Google Search Console",
                icon: "googlesearchconsole.svg",
            },
        ],
    },
    TechMarqueeRow {
        reversed: true,
        items: &[
            TechItem {
                name: "Node.js",
                icon: "nodejs.svg",
            },
            TechItem {
                name: "Express",
                icon: "express.svg",
            },
            TechItem {
                name: "PHP",
                icon: "php.svg",
            },
            TechItem {
                name: "C#",
                icon: "csharp.svg",
            },
            TechItem {
                name: "C++",
                icon: "cplusplus.svg",
            },
            TechItem {
                name: "Python",
                icon: "python.svg",
            },
            TechItem {
                name: "Rust",
                icon: "rust.svg",
            },
            TechItem {
                name: "SQLite",
                icon: "sqlite.svg",
            },
            TechItem {
                name: "Docker",
                icon: "docker.svg",
            },
            TechItem {
                name: "Supabase",
                icon: "supabase.svg",
            },
            TechItem {
                name: "Electron",
                icon: "electron.svg",
            },
            TechItem {
                name: "PC Support",
                icon: "pc-support.svg",
            },
        ],
    },
    TechMarqueeRow {
        reversed: false,
        items: &[
            TechItem {
                name: "Git",
                icon: "git.svg",
            },
            TechItem {
                name: "GitHub",
                icon: "github.svg",
            },
            TechItem {
                name: "GitHub Actions",
                icon: "githubactions.svg",
            },
            TechItem {
                name: "n8n",
                icon: "n8n.svg",
            },
            TechItem {
                name: "Claude",
                icon: "anthropic.svg",
            },
            TechItem {
                name: "Gemini AI API",
                icon: "gemini.svg",
            },
            TechItem {
                name: "OpenAI API",
                icon: "openai.svg",
            },
            TechItem {
                name: "Groq API",
                icon: "groq.svg",
            },
            TechItem {
                name: "Prompt Engineering",
                icon: "prompt-engineering.svg",
            },
            TechItem {
                name: "Google AdSense",
                icon: "googleadsense.svg",
            },
            TechItem {
                name: "Google My Business",
                icon: "googlemybusiness.svg",
            },
            TechItem {
                name: "Mailchimp",
                icon: "mailchimp.svg",
            },
            TechItem {
                name: "Networking",
                icon: "networking.svg",
            },
        ],
    },
];

pub const CERTIFICATIONS: &[Certification] = &[Certification {
    year: "2026",
    title: "Computer Systems Servicing",
    issuer: "TESDA · National Certificate II",
}];

pub const DETAIL_NAV: NavConfig = NavConfig {
    brand_href: "/",
    brand_label: "Eugene Gonzales home",
    links: &[NavLink {
        label: "Portfolio",
        href: "/#projects",
    }],
};

pub const PROJECT_DETAILS: &[ProjectDetail] = &[
    ProjectDetail {
        slug: "han12",
        title: "Han12 Study Hub",
        summary: "A Wi-Fi study session booking and management app with customer and admin workflows, live session tracking, and sales reporting.",
        tags: &["Node.js", "Express", "TypeScript", "Electron"],
        slideshow_aria_label: "Han12 app screenshots. Use the arrow keys, controls, or swipe to browse.",
        note: "Use the arrows, keyboard arrow keys, or swipe on a touch screen to explore the customer booking flow and admin tools.",
        slides: &[
            Slide {
                image: "han12-customer-booking.png",
                alt: "Han12 customer booking screen with seat type and duration choices",
                caption: "Customer booking",
                summary: "Reserve a study session by entering a name, choosing a seat, and selecting a duration.",
            },
            Slide {
                image: "han12-admin-login.png",
                alt: "Han12 administrator login screen",
                caption: "Admin login",
                summary: "A password-protected entry point for the study hub's administrative tools.",
            },
            Slide {
                image: "han12-admin-dashboard.png",
                alt: "Han12 admin operations dashboard with session and earnings summaries",
                caption: "Operations dashboard",
                summary: "See a snapshot of active sessions, earnings, pending approvals, and bookings.",
            },
            Slide {
                image: "han12-sales-report.png",
                alt: "Han12 sales report with earnings totals and session records",
                caption: "Sales report",
                summary: "Review session records and earnings across selected dates.",
            },
            Slide {
                image: "han12-session-log.png",
                alt: "Han12 session activity log showing booking, approval, and session end events",
                caption: "Session activity log",
                summary: "Track bookings through approval and session completion in an activity timeline.",
            },
            Slide {
                image: "han12-admin-settings.png",
                alt: "Han12 admin settings for password changes and session archiving",
                caption: "Admin settings",
                summary: "Manage administrator credentials and configure session archiving.",
            },
        ],
    },
    ProjectDetail {
        slug: "omada",
        title: "Omada Network Setup",
        summary: "Hands-on TP-Link Omada Controller setup for VLAN segmentation, access point management, and network monitoring.",
        tags: &["Omada Controller", "VLANs", "Wi-Fi", "Networking"],
        slideshow_aria_label: "Omada network screenshots. Use the arrow keys, controls, or swipe to browse.",
        note: "Browser chrome and sensitive network identifiers are redacted in these portfolio copies.",
        slides: &[
            Slide {
                image: "omada-vlan-topology.png",
                alt: "Omada VLAN configuration and network topology with network addresses redacted",
                caption: "VLAN and topology configuration",
                summary: "View VLAN configuration alongside a high-level network topology.",
            },
            Slide {
                image: "omada-access-point.png",
                alt: "Omada access point overview with connection and channel utilization metrics; device identifiers are redacted",
                caption: "Access point status",
                summary: "Check access point connectivity, throughput, and channel utilization.",
            },
            Slide {
                image: "omada-network-topology.png",
                alt: "Omada network topology showing connected devices with identifiers redacted",
                caption: "Network topology",
                summary: "See the gateway, switches, access points, and connected devices in one map.",
            },
            Slide {
                image: "omada-dashboard.png",
                alt: "Omada dashboard with traffic monitoring; public IP and device identifiers are redacted",
                caption: "Network monitoring dashboard",
                summary: "Monitor traffic trends, throughput, connected devices, and application usage.",
            },
        ],
    },
];

/// Looks up a project detail page by its URL slug.
#[must_use]
pub fn find_project_detail(slug: &str) -> Option<&'static ProjectDetail> {
    PROJECT_DETAILS.iter().find(|project| project.slug == slug)
}

pub const TECH_STACK_NAV: NavConfig = NavConfig {
    brand_href: "/",
    brand_label: "Home",
    links: &[
        NavLink {
            label: "Projects",
            href: "/#projects",
        },
        NavLink {
            label: "Experience",
            href: "/#experience",
        },
        NavLink {
            label: "Highlights",
            href: "/#highlights",
        },
        NavLink {
            label: "Community",
            href: "/#community",
        },
    ],
};

pub const TECH_CATEGORIES: &[TechCategory] = &[
    TechCategory {
        id: "tech-frontend",
        title: "Frontend & Web",
        items: &[
            TechItem {
                name: "HTML",
                icon: "html5.svg",
            },
            TechItem {
                name: "CSS",
                icon: "css3.svg",
            },
            TechItem {
                name: "JavaScript",
                icon: "javascript.svg",
            },
            TechItem {
                name: "TypeScript",
                icon: "typescript.svg",
            },
            TechItem {
                name: "Tailwind CSS",
                icon: "tailwindcss.svg",
            },
            TechItem {
                name: "Vite",
                icon: "vite.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-backend",
        title: "Backend & Programming",
        items: &[
            TechItem {
                name: "Node.js",
                icon: "nodejs.svg",
            },
            TechItem {
                name: "Express",
                icon: "express.svg",
            },
            TechItem {
                name: "PHP",
                icon: "php.svg",
            },
            TechItem {
                name: "C#",
                icon: "csharp.svg",
            },
            TechItem {
                name: "C++",
                icon: "cplusplus.svg",
            },
            TechItem {
                name: "Python",
                icon: "python.svg",
            },
            TechItem {
                name: "Rust",
                icon: "rust.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-data",
        title: "Databases & Infrastructure",
        items: &[
            TechItem {
                name: "SQLite",
                icon: "sqlite.svg",
            },
            TechItem {
                name: "Docker",
                icon: "docker.svg",
            },
            TechItem {
                name: "Supabase",
                icon: "supabase.svg",
            },
            TechItem {
                name: "Electron",
                icon: "electron.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-design",
        title: "Design & Content",
        items: &[
            TechItem {
                name: "Figma",
                icon: "figma.svg",
            },
            TechItem {
                name: "Canva",
                icon: "canva.svg",
            },
            TechItem {
                name: "CapCut",
                icon: "capcut.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-ai",
        title: "AI & Automation",
        items: &[
            TechItem {
                name: "Claude",
                icon: "anthropic.svg",
            },
            TechItem {
                name: "Gemini AI API",
                icon: "gemini.svg",
            },
            TechItem {
                name: "OpenAI API",
                icon: "openai.svg",
            },
            TechItem {
                name: "Groq API",
                icon: "groq.svg",
            },
            TechItem {
                name: "Prompt Engineering",
                icon: "prompt-engineering.svg",
            },
            TechItem {
                name: "n8n",
                icon: "n8n.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-workflow",
        title: "Tools & Version Control",
        items: &[
            TechItem {
                name: "Git",
                icon: "git.svg",
            },
            TechItem {
                name: "GitHub",
                icon: "github.svg",
            },
            TechItem {
                name: "GitHub Actions",
                icon: "githubactions.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-marketing",
        title: "Analytics & Marketing",
        items: &[
            TechItem {
                name: "Excel",
                icon: "microsoftexcel.svg",
            },
            TechItem {
                name: "SEO Optimization",
                icon: "seo.svg",
            },
            TechItem {
                name: "Google Analytics",
                icon: "googleanalytics.svg",
            },
            TechItem {
                name: "Google AdSense",
                icon: "googleadsense.svg",
            },
            TechItem {
                name: "Google Search Console",
                icon: "googlesearchconsole.svg",
            },
            TechItem {
                name: "Google My Business",
                icon: "googlemybusiness.svg",
            },
            TechItem {
                name: "Mailchimp",
                icon: "mailchimp.svg",
            },
        ],
    },
    TechCategory {
        id: "tech-support",
        title: "IT Support & Networking",
        items: &[
            TechItem {
                name: "PC Support",
                icon: "pc-support.svg",
            },
            TechItem {
                name: "Networking",
                icon: "networking.svg",
            },
        ],
    },
];
