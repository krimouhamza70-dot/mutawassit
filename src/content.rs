//! نموذج المحتوى: السنوات ← المواد ← المقاطع ← الدروس، مع التمارين والأسئلة والفروض.
//! المحتوى مكتوب في ملفات TOML داخل `content/` ومُضمَّن في التطبيق وقت الترجمة.

use serde::Deserialize;
use std::sync::LazyLock;

#[derive(Debug, Clone, Deserialize, PartialEq)]
#[serde(tag = "kind", rename_all = "lowercase")]
pub enum Question {
    /// اختيار من متعدد: `answer` رقم الاختيار الصحيح (من 0)
    Mcq {
        q: String,
        choices: Vec<String>,
        answer: usize,
        #[serde(default)]
        explain: String,
    },
    /// صح أم خطأ
    Tf {
        q: String,
        answer: bool,
        #[serde(default)]
        explain: String,
    },
    /// جواب عددي يكتبه التلميذ (يقبل الفاصلة أو النقطة)
    Num {
        q: String,
        answer: f64,
        #[serde(default)]
        unit: String,
        #[serde(default)]
        explain: String,
    },
}

impl Question {
    pub fn text(&self) -> &str {
        match self {
            Question::Mcq { q, .. } | Question::Tf { q, .. } | Question::Num { q, .. } => q,
        }
    }
    pub fn explain(&self) -> &str {
        match self {
            Question::Mcq { explain, .. } | Question::Tf { explain, .. } | Question::Num { explain, .. } => explain,
        }
    }
}

#[derive(Debug, Clone, Deserialize)]
pub struct Exercise {
    pub statement: String,
    pub solution: String,
    /// 1 = تطبيق مباشر، 2 = متوسط، 3 = تعمّق / وضعية إدماجية
    #[serde(default = "one")]
    pub level: u8,
}
fn one() -> u8 {
    1
}

#[derive(Debug, Clone, Deserialize)]
pub struct Lesson {
    pub id: String,
    pub title: String,
    #[serde(default)]
    pub body: String,
    #[serde(default)]
    pub exercises: Vec<Exercise>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Unit {
    pub id: String,
    pub title: String,
    pub domain: String,
    pub term: u8,
    #[serde(default)]
    pub ready: bool,
    pub lessons: Vec<Lesson>,
    #[serde(default)]
    pub questions: Vec<Question>,
    /// وضعية إدماجية للمقطع
    #[serde(default)]
    pub integration: Option<Exercise>,
}

#[derive(Debug, Clone, Deserialize)]
pub struct TestPart {
    pub points: f32,
    pub statement: String,
    pub solution: String,
}

#[derive(Debug, Clone, Deserialize)]
pub struct Test {
    pub id: String,
    /// «فرض» أو «اختبار»
    pub kind: String,
    pub term: u8,
    pub title: String,
    pub duration: String,
    pub parts: Vec<TestPart>,
}

#[derive(Debug, Clone, Deserialize)]
struct UnitFile {
    units: Vec<Unit>,
}
#[derive(Debug, Clone, Deserialize)]
struct TestFile {
    tests: Vec<Test>,
}

/// تمرين إضافي يُلحق بدرس موجود (ملف extra.toml)
#[derive(Debug, Clone, Deserialize)]
struct ExtraExercise {
    lesson: String,
    statement: String,
    solution: String,
    #[serde(default = "one")]
    level: u8,
}

/// تمارين ونماذج فروض واختبارات إضافية لمادة
#[derive(Debug, Clone, Deserialize, Default)]
struct ExtraFile {
    #[serde(default)]
    exercises: Vec<ExtraExercise>,
    #[serde(default)]
    tests: Vec<Test>,
}

#[derive(Debug, Clone)]
pub struct Course {
    pub year: u8,
    pub subject: Subject,
    pub units: Vec<Unit>,
    pub tests: Vec<Test>,
}

#[derive(Debug, Clone, Copy, PartialEq, Eq)]
pub enum Subject {
    Math,
    Arabic,
    French,
    English,
}

impl Subject {
    pub const ALL: [Subject; 4] = [Subject::Math, Subject::Arabic, Subject::French, Subject::English];
    pub fn slug(self) -> &'static str {
        match self {
            Subject::Math => "math",
            Subject::Arabic => "ar",
            Subject::French => "fr",
            Subject::English => "en",
        }
    }
    /// الفرنسية والإنجليزية تُكتبان من اليسار إلى اليمين
    pub fn is_ltr(self) -> bool {
        matches!(self, Subject::French | Subject::English)
    }
    pub fn from_slug(s: &str) -> Option<Subject> {
        Subject::ALL.into_iter().find(|x| x.slug() == s)
    }
    pub fn name(self) -> &'static str {
        match self {
            Subject::Math => "الرياضيات",
            Subject::Arabic => "اللغة العربية",
            Subject::French => "اللغة الفرنسية",
            Subject::English => "اللغة الإنجليزية",
        }
    }
    pub fn icon(self) -> &'static str {
        match self {
            Subject::Math => "📐",
            Subject::Arabic => "📖",
            Subject::French => "🇫🇷",
            Subject::English => "🇬🇧",
        }
    }
}

pub fn year_name(y: u8) -> &'static str {
    match y {
        1 => "السنة الأولى متوسط",
        2 => "السنة الثانية متوسط",
        3 => "السنة الثالثة متوسط",
        _ => "السنة الرابعة متوسط",
    }
}

/// كل الملفات المضمَّنة: (السنة، المادة، المقاطع، الفروض والاختبارات)
const SOURCES: &[(u8, &str, &str, &str, &str)] = &[
    (
        1,
        "math",
        include_str!("../content/1am/math/units.toml"),
        include_str!("../content/1am/math/tests.toml"),
        include_str!("../content/1am/math/extra.toml"),
    ),
    (
        1,
        "ar",
        include_str!("../content/1am/ar/units.toml"),
        include_str!("../content/1am/ar/tests.toml"),
        include_str!("../content/1am/ar/extra.toml"),
    ),
    (
        1,
        "fr",
        include_str!("../content/1am/fr/units.toml"),
        include_str!("../content/1am/fr/tests.toml"),
        include_str!("../content/1am/fr/extra.toml"),
    ),
    (
        1,
        "en",
        include_str!("../content/1am/en/units.toml"),
        include_str!("../content/1am/en/tests.toml"),
        include_str!("../content/1am/en/extra.toml"),
    ),
];

fn parse_all() -> Result<Vec<Course>, String> {
    SOURCES
        .iter()
        .map(|(year, subj, units, tests, extra)| {
            let mut u: UnitFile = toml::from_str(units).map_err(|e| format!("{year}/{subj} units: {e}"))?;
            let t: TestFile = toml::from_str(tests).map_err(|e| format!("{year}/{subj} tests: {e}"))?;
            let x: ExtraFile = toml::from_str(extra).map_err(|e| format!("{year}/{subj} extra: {e}"))?;
            for e in x.exercises {
                let lesson = u
                    .units
                    .iter_mut()
                    .flat_map(|u| u.lessons.iter_mut())
                    .find(|l| l.id == e.lesson)
                    .ok_or_else(|| format!("{year}/{subj} extra: unknown lesson {}", e.lesson))?;
                lesson.exercises.push(Exercise { statement: e.statement, solution: e.solution, level: e.level });
            }
            for u in &mut u.units {
                for l in &mut u.lessons {
                    l.exercises.sort_by_key(|e| e.level); // من الأسهل إلى الأصعب
                }
            }
            let mut tests = t.tests;
            tests.extend(x.tests);
            // حسب الفصل، والفروض قبل الاختبارات
            tests.sort_by_key(|t| (t.term, !is_short_test(&t.kind)));
            Ok(Course { year: *year, subject: Subject::from_slug(subj).ok_or("subject")?, units: u.units, tests })
        })
        .collect()
}

/// «فرض» وما يقابله في اللغات الأجنبية
pub fn is_short_test(kind: &str) -> bool {
    matches!(kind, "فرض" | "Devoir" | "Test")
}

pub static COURSES: LazyLock<Vec<Course>> =
    LazyLock::new(|| parse_all().expect("المحتوى المضمَّن غير صالح"));

pub fn course(year: u8, subject: Subject) -> Option<&'static Course> {
    COURSES.iter().find(|c| c.year == year && c.subject == subject)
}

pub fn find_unit(year: u8, subject: Subject, unit: &str) -> Option<&'static Unit> {
    course(year, subject)?.units.iter().find(|u| u.id == unit)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn content_parses_and_is_consistent() {
        let courses = parse_all().unwrap();
        let mut ids = std::collections::HashSet::new();
        for c in &courses {
            assert!(!c.units.is_empty());
            for u in &c.units {
                assert!(ids.insert(u.id.clone()), "duplicate unit id {}", u.id);
                assert!(!u.lessons.is_empty(), "unit {} has no lessons", u.id);
                if u.ready {
                    assert!(u.questions.len() >= 8, "ready unit {} needs ≥8 questions", u.id);
                }
                for l in &u.lessons {
                    assert!(ids.insert(l.id.clone()), "duplicate lesson id {}", l.id);
                    for line in l.body.lines() {
                        if let Some(n) = line.trim().strip_prefix("{fig:").and_then(|x| x.strip_suffix('}')) {
                            assert!(crate::figures::figure(n).is_some(), "unknown figure {n} in {}", l.id);
                        }
                    }
                    if u.ready {
                        assert!(!l.body.trim().is_empty(), "lesson {} empty", l.id);
                        assert!(!l.exercises.is_empty(), "lesson {} has no exercises", l.id);
                    }
                }
                for q in &u.questions {
                    if let Question::Mcq { choices, answer, .. } = q {
                        assert!(*answer < choices.len(), "bad answer index in {}: {}", u.id, q.text());
                        let mut s = choices.clone();
                        s.sort();
                        s.dedup();
                        assert_eq!(s.len(), choices.len(), "duplicate choices: {}", q.text());
                    }
                }
            }
            for t in &c.tests {
                let total: f32 = t.parts.iter().map(|p| p.points).sum();
                assert!((total - 20.0).abs() < 1e-3, "test {} totals {} not 20", t.id, total);
            }
        }
    }
}
