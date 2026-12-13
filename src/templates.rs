use askama::Template;

use crate::data::{
    Achievement, Certification, Experience, LocalizedStr, Project, ProjectCategory, ResumeData,
    SkillGroup,
};
use crate::i18n::Lang;

pub fn pick(s: &LocalizedStr, lang: Lang) -> String {
    match lang {
        Lang::En => s.en.clone(),
        Lang::Ms => s.ms.clone(),
    }
}

pub struct ProjectView {
    pub title: String,
    pub description: String,
    pub category_label: String,
    pub role: String,
    pub stack: Vec<String>,
    pub live_link: Option<String>,
    pub repo_link: Option<String>,
    pub metrics: Vec<String>,
}

impl ProjectView {
    pub fn from_project(p: &Project, lang: Lang) -> Self {
        Self {
            title: pick(&p.title, lang),
            description: pick(&p.description, lang),
            category_label: p.category.label(lang).to_owned(),
            role: pick(&p.role, lang),
            stack: p.stack.clone(),
            live_link: p.live_link.clone(),
            repo_link: p.repo_link.clone(),
            metrics: p.metrics.clone(),
        }
    }
}

pub struct CategoryChip {
    pub code: &'static str,
    pub label: &'static str,
    pub selected: bool,
}

pub fn build_category_chips(lang: Lang, selected: Option<ProjectCategory>) -> Vec<CategoryChip> {
    let all = [
        ("all", ProjectCategory::All, selected.is_none()),
        (
            "cloud-infra",
            ProjectCategory::CloudInfra,
            selected == Some(ProjectCategory::CloudInfra),
        ),
        (
            "rust",
            ProjectCategory::Rust,
            selected == Some(ProjectCategory::Rust),
        ),
        (
            "ai-data",
            ProjectCategory::AiData,
            selected == Some(ProjectCategory::AiData),
        ),
        (
            "web",
            ProjectCategory::Web,
            selected == Some(ProjectCategory::Web),
        ),
    ];

    all.into_iter()
        .map(|(code, cat, is_sel)| CategoryChip {
            code,
            label: cat.label(lang),
            selected: is_sel,
        })
        .collect()
}

pub struct AchievementView {
    pub title: String,
    pub event: String,
    pub category: String,
    pub year: String,
}

impl AchievementView {
    pub fn from_item(a: &Achievement, lang: Lang) -> Self {
        Self {
            title: pick(&a.title, lang),
            event: pick(&a.event, lang),
            category: pick(&a.category, lang),
            year: a.year.clone(),
        }
    }
}

pub struct CertificationView {
    pub issuer: String,
    pub name: String,
    pub level: String,
    pub year: String,
}

impl CertificationView {
    pub fn from_item(c: &Certification, lang: Lang) -> Self {
        Self {
            issuer: pick(&c.issuer, lang),
            name: pick(&c.name, lang),
            level: pick(&c.level, lang),
            year: c.year.clone(),
        }
    }
}

pub struct ExperienceView {
    pub org: String,
    pub role: String,
    pub description: String,
    pub period: String,
}

impl ExperienceView {
    pub fn from_item(e: &Experience, lang: Lang) -> Self {
        Self {
            org: pick(&e.org, lang),
            role: pick(&e.role, lang),
            description: pick(&e.description, lang),
            period: pick(&e.period, lang),
        }
    }
}

pub struct SkillGroupView {
    pub domain: String,
    pub items: Vec<String>,
}

impl SkillGroupView {
    pub fn from_item(s: &SkillGroup, lang: Lang) -> Self {
        Self {
            domain: pick(&s.domain, lang),
            items: s.items.clone(),
        }
    }
}

#[derive(Template)]
#[template(path = "home.html")]
pub struct HomeTemplate {
    pub lang_code: &'static str,
    pub is_ms: bool,
    pub active_nav: &'static str,
    pub request_path: String,
    pub page_title: String,
    pub page_description: String,
    pub name: String,
    pub role: String,
    pub location: String,
    pub bio: String,
    pub email: String,
    pub telegram: String,
    pub telegram_url: String,
    pub education_summary: String,
    pub featured_projects: Vec<ProjectView>,
}

#[derive(Template)]
#[template(path = "projects.html")]
pub struct ProjectsTemplate {
    pub lang_code: &'static str,
    pub is_ms: bool,
    pub active_nav: &'static str,
    pub request_path: String,
    pub page_title: String,
    pub page_description: String,
    pub category_chips: Vec<CategoryChip>,
    pub projects: Vec<ProjectView>,
}

#[derive(Template)]
#[template(path = "partials/project_cards.html")]
pub struct ProjectCardsPartial {
    pub is_ms: bool,
    pub projects: Vec<ProjectView>,
}

#[derive(Template)]
#[template(path = "resume.html")]
pub struct ResumeTemplate {
    pub lang_code: &'static str,
    pub is_ms: bool,
    pub active_nav: &'static str,
    pub request_path: String,
    pub page_title: String,
    pub page_description: String,
    pub name: String,
    pub role: String,
    pub location: String,
    pub email: String,
    pub telegram: String,
    pub edu_institution: String,
    pub edu_qualification: String,
    pub edu_field: String,
    pub edu_location: String,
    pub edu_status: String,
    pub edu_expected: String,
    pub achievements: Vec<AchievementView>,
    pub certifications: Vec<CertificationView>,
    pub experience: Vec<ExperienceView>,
    pub skills: Vec<SkillGroupView>,
}

impl ResumeTemplate {
    pub fn from_resume(resume: &ResumeData, lang: Lang) -> Self {
        let is_ms = lang == Lang::Ms;
        Self {
            lang_code: lang.as_code(),
            is_ms,
            active_nav: "resume",
            request_path: "/resume".to_owned(),
            page_title: "Resume".to_owned(),
            page_description: pick(&resume.profile.bio, lang),
            name: pick(&resume.profile.name, lang),
            role: pick(&resume.profile.role, lang),
            location: pick(&resume.profile.location, lang),
            email: resume.profile.email.clone(),
            telegram: resume.profile.telegram.clone(),
            edu_institution: pick(&resume.education.institution, lang),
            edu_qualification: pick(&resume.education.qualification, lang),
            edu_field: pick(&resume.education.field, lang),
            edu_location: pick(&resume.education.location, lang),
            edu_status: pick(&resume.education.status, lang),
            edu_expected: resume.education.expected.clone(),
            achievements: resume
                .achievements
                .iter()
                .map(|a| AchievementView::from_item(a, lang))
                .collect(),
            certifications: resume
                .certifications
                .iter()
                .map(|c| CertificationView::from_item(c, lang))
                .collect(),
            experience: resume
                .experience
                .iter()
                .map(|e| ExperienceView::from_item(e, lang))
                .collect(),
            skills: resume
                .skills
                .iter()
                .map(|s| SkillGroupView::from_item(s, lang))
                .collect(),
        }
    }
}

#[derive(Template)]
#[template(path = "contact.html")]
pub struct ContactTemplate {
    pub lang_code: &'static str,
    pub is_ms: bool,
    pub active_nav: &'static str,
    pub request_path: String,
    pub page_title: String,
    pub page_description: String,
    pub email: String,
    pub telegram: String,
    pub telegram_url: String,
    pub github: String,
}
