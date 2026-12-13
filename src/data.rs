use crate::i18n::Lang;
use serde::Serialize;

/// Top-level site profile used across pages and APIs.
#[derive(Debug, Clone, Serialize)]
pub struct SiteProfile {
    pub name: LocalizedStr,
    pub role: LocalizedStr,
    pub location: LocalizedStr,
    pub bio: LocalizedStr,
    pub email: String,
    pub telegram: String,
    pub telegram_url: String,
    pub github: String,
}

/// A bilingual string: English is authoritative; BM is the Malaysian translation.
/// English tech terms (server, cloud, dashboard, deploy, backend, link, file)
/// are kept as-is in both languages. Zero Indonesian drift.
#[derive(Debug, Clone, Serialize)]
pub struct LocalizedStr {
    pub en: String,
    pub ms: String,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq, Serialize)]
pub enum ProjectCategory {
    All,
    CloudInfra,
    Rust,
    AiData,
    Web,
}

impl ProjectCategory {
    pub fn label(&self, lang: Lang) -> &'static str {
        match lang {
            Lang::En => match self {
                ProjectCategory::All => "All",
                ProjectCategory::CloudInfra => "Cloud & Infra",
                ProjectCategory::Rust => "Rust",
                ProjectCategory::AiData => "AI & Data",
                ProjectCategory::Web => "Web",
            },
            Lang::Ms => match self {
                ProjectCategory::All => "Semua",
                ProjectCategory::CloudInfra => "Cloud & Infrastruktur",
                ProjectCategory::Rust => "Rust",
                ProjectCategory::AiData => "AI & Data",
                ProjectCategory::Web => "Web",
            },
        }
    }

    pub fn from_code(s: &str) -> Option<ProjectCategory> {
        match s {
            "cloud-infra" => Some(ProjectCategory::CloudInfra),
            "rust" => Some(ProjectCategory::Rust),
            "ai-data" => Some(ProjectCategory::AiData),
            "web" => Some(ProjectCategory::Web),
            _ => None,
        }
    }
}

#[derive(Debug, Clone, Serialize)]
pub struct Project {
    pub id: String,
    pub title: LocalizedStr,
    pub description: LocalizedStr,
    pub category: ProjectCategory,
    pub role: LocalizedStr,
    pub stack: Vec<String>,
    pub live_link: Option<String>,
    pub repo_link: Option<String>,
    pub metrics: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Education {
    pub institution: LocalizedStr,
    pub qualification: LocalizedStr,
    pub field: LocalizedStr,
    pub location: LocalizedStr,
    pub status: LocalizedStr,
    pub expected: String,
}

#[derive(Debug, Clone, Serialize)]
pub struct Achievement {
    pub title: LocalizedStr,
    pub event: LocalizedStr,
    pub category: LocalizedStr,
    pub year: String,
    pub placement: LocalizedStr,
}

#[derive(Debug, Clone, Serialize)]
pub struct Certification {
    pub issuer: LocalizedStr,
    pub name: LocalizedStr,
    pub level: LocalizedStr,
    pub year: String,
    pub count: Option<u32>,
}

#[derive(Debug, Clone, Serialize)]
pub struct Experience {
    pub org: LocalizedStr,
    pub role: LocalizedStr,
    pub description: LocalizedStr,
    pub period: LocalizedStr,
}

#[derive(Debug, Clone, Serialize)]
pub struct SkillGroup {
    pub domain: LocalizedStr,
    pub items: Vec<String>,
}

#[derive(Debug, Clone, Serialize)]
pub struct ResumeData {
    pub profile: SiteProfile,
    pub education: Education,
    pub achievements: Vec<Achievement>,
    pub certifications: Vec<Certification>,
    pub experience: Vec<Experience>,
    pub skills: Vec<SkillGroup>,
}

impl ResumeData {
    pub fn verified() -> Self {
        Self {
            profile: SiteProfile {
                name: LocalizedStr {
                    en: "Muhammad Nor Adam bin Ainoor".into(),
                    ms: "Muhammad Nor Adam bin Ainoor".into(),
                },
                role: LocalizedStr {
                    en: "Cloud & Full-Stack Rust Engineer".into(),
                    ms: "Jurutera Cloud & Full-Stack Rust".into(),
                },
                location: LocalizedStr {
                    en: "Besut, Terengganu, Malaysia".into(),
                    ms: "Besut, Terengganu, Malaysia".into(),
                },
                bio: LocalizedStr {
                    en: "Diploma Teknologi Komputer (Komputasi Awan) candidate at TVETMARA Besut. WSMB 2026 Silver Medal (Cloud Computing) and iCompEx 2026 Bronze Medal (SMARTGUARD AI-IOT). RunCloud Certified Professional Cloud Practitioner (Advanced). 6x Cisco Networking Academy certifications. FYP Group Leader and Account Executive at UNION IV Multi-Service Solutions."
                        .into(),
                    ms: "Calon Diploma Teknologi Komputer (Komputasi Awan) di TVETMARA Besut. Pingat Perak WSMB 2026 (Cloud Computing) dan Pingat Gangsa iCompEx 2026 (SMARTGUARD AI-IOT). RunCloud Certified Professional Cloud Practitioner (Advanced). 6 sijil Cisco Networking Academy. Ketua Kumpulan FYP dan Pegawai Akaun di UNION IV Multi-Service Solutions."
                        .into(),
                },
                email: "muhammadnoradamainoor@gmail.com".into(),
                telegram: "@Norz_a".into(),
                telegram_url: "https://t.me/Norz_a".into(),
                github: "https://github.com/norz01".into(),
            },
            education: Education {
                institution: LocalizedStr {
                    en: "TVETMARA Besut".into(),
                    ms: "TVETMARA Besut".into(),
                },
                qualification: LocalizedStr {
                    en: "Diploma Teknologi Komputer".into(),
                    ms: "Diploma Teknologi Komputer".into(),
                },
                field: LocalizedStr {
                    en: "Komputasi Awan (Cloud Computing)".into(),
                    ms: "Komputasi Awan (Cloud Computing)".into(),
                },
                location: LocalizedStr {
                    en: "Besut, Terengganu, Malaysia".into(),
                    ms: "Besut, Terengganu, Malaysia".into(),
                },
                status: LocalizedStr {
                    en: "In progress".into(),
                    ms: "Sedang berlangsung".into(),
                },
                expected: "July 2027".into(),
            },
            achievements: vec![
                Achievement {
                    title: LocalizedStr {
                        en: "Silver Medal — Cloud Computing".into(),
                        ms: "Pingat Perak — Cloud Computing".into(),
                    },
                    event: LocalizedStr {
                        en: "WorldSkills Malaysia (WSMB) 2026".into(),
                        ms: "WorldSkills Malaysia (WSMB) 2026".into(),
                    },
                    category: LocalizedStr {
                        en: "Cloud Computing".into(),
                        ms: "Cloud Computing".into(),
                    },
                    year: "2026".into(),
                    placement: LocalizedStr {
                        en: "2nd place (Silver)".into(),
                        ms: "Tempat 2 (Perak)".into(),
                    },
                },
                Achievement {
                    title: LocalizedStr {
                        en: "Bronze Medal — SMARTGUARD AI-IOT".into(),
                        ms: "Pingat Gangsa — SMARTGUARD AI-IOT".into(),
                    },
                    event: LocalizedStr {
                        en: "iCompEx 2026".into(),
                        ms: "iCompEx 2026".into(),
                    },
                    category: LocalizedStr {
                        en: "AI-IOT Innovation".into(),
                        ms: "Inovasi AI-IOT".into(),
                    },
                    year: "2026".into(),
                    placement: LocalizedStr {
                        en: "3rd place (Bronze)".into(),
                        ms: "Tempat 3 (Gangsa)".into(),
                    },
                },
            ],
            certifications: vec![
                Certification {
                    issuer: LocalizedStr {
                        en: "RunCloud".into(),
                        ms: "RunCloud".into(),
                    },
                    name: LocalizedStr {
                        en: "Certified Professional Cloud Practitioner".into(),
                        ms: "Certified Professional Cloud Practitioner".into(),
                    },
                    level: LocalizedStr {
                        en: "Advanced".into(),
                        ms: "Advanced".into(),
                    },
                    year: "2026".into(),
                    count: None,
                },
                Certification {
                    issuer: LocalizedStr {
                        en: "Cisco Networking Academy".into(),
                        ms: "Cisco Networking Academy".into(),
                    },
                    name: LocalizedStr {
                        en: "CCNA".into(),
                        ms: "CCNA".into(),
                    },
                    level: LocalizedStr {
                        en: "3x".into(),
                        ms: "3x".into(),
                    },
                    year: "2026".into(),
                    count: Some(3),
                },
                Certification {
                    issuer: LocalizedStr {
                        en: "Cisco Networking Academy".into(),
                        ms: "Cisco Networking Academy".into(),
                    },
                    name: LocalizedStr {
                        en: "Cybersecurity".into(),
                        ms: "Cybersecurity".into(),
                    },
                    level: LocalizedStr {
                        en: "1x".into(),
                        ms: "1x".into(),
                    },
                    year: "2026".into(),
                    count: Some(1),
                },
                Certification {
                    issuer: LocalizedStr {
                        en: "Cisco Networking Academy".into(),
                        ms: "Cisco Networking Academy".into(),
                    },
                    name: LocalizedStr {
                        en: "Linux Essentials".into(),
                        ms: "Linux Essentials".into(),
                    },
                    level: LocalizedStr {
                        en: "1x".into(),
                        ms: "1x".into(),
                    },
                    year: "2026".into(),
                    count: Some(1),
                },
                Certification {
                    issuer: LocalizedStr {
                        en: "Cisco Networking Academy".into(),
                        ms: "Cisco Networking Academy".into(),
                    },
                    name: LocalizedStr {
                        en: "Linux Unhatched".into(),
                        ms: "Linux Unhatched".into(),
                    },
                    level: LocalizedStr {
                        en: "1x".into(),
                        ms: "1x".into(),
                    },
                    year: "2026".into(),
                    count: Some(1),
                },
            ],
            experience: vec![
                Experience {
                    org: LocalizedStr {
                        en: "UNION IV Multi-Service Solutions".into(),
                        ms: "UNION IV Multi-Service Solutions".into(),
                    },
                    role: LocalizedStr {
                        en: "FYP Group Leader & Account Executive".into(),
                        ms: "Ketua Kumpulan FYP & Pegawai Akaun".into(),
                    },
                    description: LocalizedStr {
                        en: "Led final-year project group and managed client accounts for a multi-service solutions provider."
                            .into(),
                        ms: "Memimpin kumpulan projek tahun akhir dan mengurus akaun klien untuk penyedia perkhidmatan pelbagai perkhidmatan."
                            .into(),
                    },
                    period: LocalizedStr {
                        en: "2026 – Present".into(),
                        ms: "2026 – Kini".into(),
                    },
                },
            ],
            skills: vec![
                SkillGroup {
                    domain: LocalizedStr {
                        en: "Cloud & Homelab".into(),
                        ms: "Cloud & Rumah Rangkaian".into(),
                    },
                    items: vec![
                        "Proxmox VE".into(),
                        "LXC containers".into(),
                        "Tesla T4 GPU".into(),
                        "Cloudflare Tunnels".into(),
                        "Cloudreve".into(),
                        "Ollama".into(),
                        "Colibri".into(),
                        "RunCloud".into(),
                    ],
                },
                SkillGroup {
                    domain: LocalizedStr {
                        en: "Full-Stack Rust".into(),
                        ms: "Full-Stack Rust".into(),
                    },
                    items: vec![
                        "Axum".into(),
                        "Askama".into(),
                        "Dioxus 0.7".into(),
                        "Tokio".into(),
                        "Serde".into(),
                        "9router-rust".into(),
                    ],
                },
                SkillGroup {
                    domain: LocalizedStr {
                        en: "AI & Data Systems".into(),
                        ms: "Sistem AI & Data".into(),
                    },
                    items: vec![
                        "Streamlit".into(),
                        "Moodle".into(),
                        "Gemini API".into(),
                        "n8n".into(),
                        "Ollama".into(),
                    ],
                },
                SkillGroup {
                    domain: LocalizedStr {
                        en: "Web Platforms".into(),
                        ms: "Platform Web".into(),
                    },
                    items: vec![
                        "HTMX".into(),
                        "Material Design 3".into(),
                        "HTML/CSS".into(),
                        "JavaScript".into(),
                    ],
                },
                SkillGroup {
                    domain: LocalizedStr {
                        en: "Networking".into(),
                        ms: "Rangkaian".into(),
                    },
                    items: vec![
                        "CCNA".into(),
                        "Cybersecurity".into(),
                        "Linux Essentials".into(),
                        "Linux Unhatched".into(),
                    ],
                },
            ],
        }
    }
}

/// All verified portfolio projects.
pub fn all_projects() -> Vec<Project> {
    vec![
        Project {
            id: "tvet-dashboard".into(),
            title: LocalizedStr {
                en: "TVETMARA Besut Skills & Talent Development Dashboard".into(),
                ms: "Dashboard Kemahiran & Pembangunan Bakat TVETMARA Besut".into(),
            },
            description: LocalizedStr {
                en: "Dashboard for tracking student skills and talent development at TVETMARA Besut, hosted at dashboard.tvetdfk.com."
                    .into(),
                ms: "Dashboard untuk melacak kemahiran dan pembangunan bakat pelajar di TVETMARA Besut, dihosting di dashboard.tvetdfk.com."
                    .into(),
            },
            category: ProjectCategory::Web,
            role: LocalizedStr {
                en: "Full-Stack Developer".into(),
                ms: "Pengembang Full-Stack".into(),
            },
            stack: vec!["Axum".into(), "Askama".into(), "HTMX".into(), "PostgreSQL".into()],
            live_link: Some("https://dashboard.tvetdfk.com".into()),
            repo_link: Some("https://github.com/norz01/tvet-dashboard".into()),
            metrics: vec!["100+ student records tracked".into(), "Live dashboard uptime".into()],
        },
        Project {
            id: "mc-rust-launcher".into(),
            title: LocalizedStr {
                en: "MCRustLauncher".into(),
                ms: "MCRustLauncher".into(),
            },
            description: LocalizedStr {
                en: "Minecraft launcher written in Rust with Dioxus 0.7 GUI, `#![forbid(unsafe_code)]` for memory safety guarantees."
                    .into(),
                ms: "Peluncur Minecraft ditulis dalam Rust dengan GUI Dioxus 0.7, `#![forbid(unsafe_code)]` untuk jaminan keselamatan memori."
                    .into(),
            },
            category: ProjectCategory::Rust,
            role: LocalizedStr {
                en: "Solo Developer".into(),
                ms: "Pengembang Sendiri".into(),
            },
            stack: vec!["Rust".into(), "Dioxus 0.7".into()],
            live_link: None,
            repo_link: Some("https://github.com/norz01/MCRustLauncher".into()),
            metrics: vec!["#![forbid(unsafe_code)]".into(), "Dioxus 0.7 GUI".into()],
        },
        Project {
            id: "9router-rust".into(),
            title: LocalizedStr {
                en: "9router-rust".into(),
                ms: "9router-rust".into(),
            },
            description: LocalizedStr {
                en: "Rust HTTP router with 48+ routes and 331 tests covering static, parameter, and wildcard matching."
                    .into(),
                ms: "Router HTTP Rust dengan 48+ laluan dan 331 ujian yang menangani pencocokan laluan statik, parameter, dan generik."
                    .into(),
            },
            category: ProjectCategory::Rust,
            role: LocalizedStr {
                en: "Solo Developer".into(),
                ms: "Pengembang Sendiri".into(),
            },
            stack: vec!["Rust".into(), "HTTP".into(), "Testing".into()],
            live_link: None,
            repo_link: Some("https://github.com/norz01/9router-rust".into()),
            metrics: vec!["48+ HTTP routes".into(), "331 tests".into()],
        },
        Project {
            id: "proxmox-homelab".into(),
            title: LocalizedStr {
                en: "Proxmox VE & Tesla T4 GPU Homelab".into(),
                ms: "Rumah Rangkaian Proxmox VE & Tesla T4 GPU".into(),
            },
            description: LocalizedStr {
                en: "Self-hosted homelab running Proxmox VE with LXC containers, Cloudflare Tunnels, Cloudreve file server, and Colibri/Ollama AI backend on a Tesla T4 GPU."
                    .into(),
                ms: "Rumah rangkaian sendiri yang menjalankan Proxmox VE dengan bekas LXC, Cloudflare Tunnels, pelanggan fail Cloudreve, dan backend AI Colibri/Ollama pada GPU Tesla T4."
                    .into(),
            },
            category: ProjectCategory::CloudInfra,
            role: LocalizedStr {
                en: "Homelab Operator".into(),
                ms: "Pengendara Rumah Rangkaian".into(),
            },
            stack: vec!["Proxmox VE".into(), "LXC".into(), "Cloudflare Tunnel".into(), "Cloudreve".into(), "Ollama".into(), "Colibri".into(), "Tesla T4".into()],
            live_link: None,
            repo_link: None,
            metrics: vec!["LXC containers".into(), "Cloudflare Tunnels".into(), "Tesla T4 GPU".into()],
        },
        Project {
            id: "spm-chatbot".into(),
            title: LocalizedStr {
                en: "SPM Graduate Program Advisor Chatbot".into(),
                ms: "Chatbot Penasihat Program Lulusan SPM".into(),
            },
            description: LocalizedStr {
                en: "AI chatbot advising SPM graduates on program options, hosted at tvetmara.tvetdfk.com."
                    .into(),
                ms: "Chatbot AI yang menasihati lulusan SPM tentang pilihan program, dihosting di tvetmara.tvetdfk.com."
                    .into(),
            },
            category: ProjectCategory::AiData,
            role: LocalizedStr {
                en: "AI Developer".into(),
                ms: "Pengembang AI".into(),
            },
            stack: vec!["Streamlit".into(), "Gemini API".into()],
            live_link: Some("https://tvetmara.tvetdfk.com".into()),
            repo_link: None,
            metrics: vec!["SPM program guidance".into(), "AI chatbot".into()],
        },
        Project {
            id: "ai-elearning".into(),
            title: LocalizedStr {
                en: "AI-Enhanced E-Learning Platform".into(),
                ms: "Platform Pembelajaran Dalam Talian Diperbaiki AI".into(),
            },
            description: LocalizedStr {
                en: "E-learning platform integrating Streamlit with Moodle and the Gemini API for AI-enhanced learning."
                    .into(),
                ms: "Platform pembelajaran dalam talian yang mengintegrasikan Streamlit dengan Moodle dan API Gemini untuk pembelajaran yang diperbaiki AI."
                    .into(),
            },
            category: ProjectCategory::AiData,
            role: LocalizedStr {
                en: "AI Developer".into(),
                ms: "Pengembang AI".into(),
            },
            stack: vec!["Streamlit".into(), "Moodle".into(), "Gemini API".into()],
            live_link: None,
            repo_link: None,
            metrics: vec!["Moodle integration".into(), "Gemini API".into()],
        },
        Project {
            id: "n8n-automation".into(),
            title: LocalizedStr {
                en: "Workflow Automation".into(),
                ms: "Automasi Aliran Kerja".into(),
            },
            description: LocalizedStr {
                en: "Workflow automation connecting n8n with the Gemini API for AI-driven task automation."
                    .into(),
                ms: "Automasi aliran kerja yang menghubungkan n8n dengan API Gemini untuk automasi tugas yang dijalankan AI."
                    .into(),
            },
            category: ProjectCategory::AiData,
            role: LocalizedStr {
                en: "Automation Developer".into(),
                ms: "Pengembang Automasi".into(),
            },
            stack: vec!["n8n".into(), "Gemini API".into()],
            live_link: None,
            repo_link: None,
            metrics: vec!["n8n workflows".into(), "Gemini API".into()],
        },
        Project {
            id: "traveloloq".into(),
            title: LocalizedStr {
                en: "Traveloloq".into(),
                ms: "Traveloloq".into(),
            },
            description: LocalizedStr {
                en: "Travel booking platform at traveloloq.my."
                    .into(),
                ms: "Platform tempahan perjalanan di traveloloq.my."
                    .into(),
            },
            category: ProjectCategory::Web,
            role: LocalizedStr {
                en: "Developer".into(),
                ms: "Pengembang".into(),
            },
            stack: vec!["Web".into()],
            live_link: Some("https://traveloloq.my".into()),
            repo_link: None,
            metrics: vec!["Live booking platform".into()],
        },
    ]
}

/// Return all projects, or those matching the requested category. An unknown
/// category gracefully returns all projects (HTTP 200, no error).
pub fn filter_projects_by_category(
    projects: &[Project],
    category: Option<ProjectCategory>,
) -> Vec<Project> {
    match category {
        Some(cat) => projects
            .iter()
            .filter(|p| p.category == cat)
            .cloned()
            .collect(),
        None => projects.to_vec(),
    }
}
