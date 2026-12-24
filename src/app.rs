//! واجهة التطبيق: التنقل بعنوان الصفحة (#/...) حتى يعمل زر الرجوع في Android.

use crate::content::{self, year_name, Course, Exercise, Question, Subject, Test, Unit};
use crate::gen::{self, check_num, Rng};
use crate::markup::{inline, render};
use crate::progress::Progress;
use leptos::prelude::*;
use std::sync::{Arc, Mutex};
use std::time::Duration;

// ------------------------------------------------------------------ التنقل

#[derive(Clone, Debug, PartialEq)]
enum Route {
    Home,
    Year(u8),
    Course(u8, Subject),
    Unit(u8, Subject, String),
    Lesson(u8, Subject, String),
    Quiz(u8, Subject, String),
    Tests(u8, Subject),
    Test(u8, Subject, String),
    Games(u8, Subject),
    Game(u8, Subject, String),
}

impl Route {
    /// المادة التي تخصّها الصفحة (لتحديد اتجاه الكتابة)
    fn subject(&self) -> Option<Subject> {
        match self {
            Route::Course(_, s) | Route::Unit(_, s, _) | Route::Lesson(_, s, _) | Route::Quiz(_, s, _)
            | Route::Tests(_, s) | Route::Test(_, s, _) | Route::Games(_, s) | Route::Game(_, s, _) => Some(*s),
            _ => None,
        }
    }

    fn parse(hash: &str) -> Route {
        let p: Vec<&str> = hash.trim_start_matches('#').split('/').filter(|s| !s.is_empty()).collect();
        let year = |s: &str| s.parse::<u8>().ok().filter(|y| (1..=4).contains(y));
        (|| match p.as_slice() {
            ["y", y] => year(y).map(Route::Year),
            ["y", y, s] => Some(Route::Course(year(y)?, Subject::from_slug(s)?)),
            ["y", y, s, kind, id] => {
                let (y, s, id) = (year(y)?, Subject::from_slug(s)?, decode(id));
                match *kind {
                    "u" => Some(Route::Unit(y, s, id)),
                    "l" => Some(Route::Lesson(y, s, id)),
                    "q" => Some(Route::Quiz(y, s, id)),
                    "t" => Some(Route::Test(y, s, id)),
                    "g" => Some(Route::Game(y, s, id)),
                    _ => None,
                }
            }
            ["y", y, s, "tests"] => Some(Route::Tests(year(y)?, Subject::from_slug(s)?)),
            ["y", y, s, "games"] => Some(Route::Games(year(y)?, Subject::from_slug(s)?)),
            _ => None,
        })()
        .unwrap_or(Route::Home)
    }
}

fn decode(s: &str) -> String {
    js_sys::decode_uri_component(s).ok().and_then(|v| v.as_string()).unwrap_or_else(|| s.to_string())
}

fn href(y: u8, s: Subject, rest: &str) -> String {
    if rest.is_empty() {
        format!("#/y/{y}/{}", s.slug())
    } else {
        format!("#/y/{y}/{}/{rest}", s.slug())
    }
}

fn current_hash() -> String {
    window().location().hash().unwrap_or_default()
}

fn go_back() {
    let _ = window().history().and_then(|h| h.back());
}

// ------------------------------------------------------------------ الحالة العامة

#[derive(Clone, Copy)]
struct Store(RwSignal<Progress>);

impl Store {
    fn update(&self, f: impl FnOnce(&mut Progress)) {
        self.0.update(|p| {
            f(p);
            p.save();
        });
    }
}

fn store() -> Store {
    expect_context::<Store>()
}

#[component]
pub fn App() -> impl IntoView {
    let route = RwSignal::new(Route::parse(&current_hash()));
    let _h = window_event_listener(leptos::ev::hashchange, move |_| {
        route.set(Route::parse(&current_hash()));
        window().scroll_to_with_x_and_y(0.0, 0.0);
    });
    provide_context(Store(RwSignal::new(Progress::load())));
    let points = move || store().0.with(|p| p.points);

    view! {
        <header class="bar">
            {move || (route.get() != Route::Home).then(|| view! {
                <button class="back" on:click=|_| go_back() aria-label="رجوع">"→"</button>
            })}
            <a class="brand" href="#/">"متوسطي"</a>
            <span class="points" title="نقاطك">"⭐ " {points}</span>
        </header>
        <main class:ltr=move || route.with(|r| r.subject().is_some_and(|s| s.is_ltr()))>
            {move || match route.get() {
                Route::Home => view! { <Home/> }.into_any(),
                Route::Year(y) => view! { <YearPage year=y/> }.into_any(),
                Route::Course(y, s) => view! { <CoursePage year=y subject=s/> }.into_any(),
                Route::Unit(y, s, id) => view! { <UnitPage year=y subject=s id=id/> }.into_any(),
                Route::Lesson(y, s, id) => view! { <LessonPage year=y subject=s id=id/> }.into_any(),
                Route::Quiz(y, s, id) => view! { <UnitQuiz year=y subject=s id=id/> }.into_any(),
                Route::Tests(y, s) => view! { <TestsPage year=y subject=s/> }.into_any(),
                Route::Test(y, s, id) => view! { <TestPage year=y subject=s id=id/> }.into_any(),
                Route::Games(y, s) => view! { <GamesPage year=y subject=s/> }.into_any(),
                Route::Game(y, s, id) => view! { <GamePage year=y subject=s id=id/> }.into_any(),
            }}
        </main>
    }
}

// ------------------------------------------------------------------ الصفحات

#[component]
fn Home() -> impl IntoView {
    view! {
        <section class="hero">
            <h1>"متوسطي"</h1>
            <p>"دروس، تمارين، فروض، اختبارات وألعاب لتلاميذ التعليم المتوسط"</p>
        </section>
        <div class="grid">
            {(1..=4u8).map(|y| {
                let has = content::COURSES.iter().any(|c| c.year == y);
                view! {
                    <a class="card big" class:soon=!has href=format!("#/y/{y}")>
                        <span class="num">{y}</span>
                        <b>{year_name(y)}</b>
                        {(!has).then(|| view! { <small>"قريبًا"</small> })}
                    </a>
                }
            }).collect_view()}
        </div>
    }
}

#[component]
fn YearPage(year: u8) -> impl IntoView {
    view! {
        <h2>{year_name(year)}</h2>
        <div class="grid">
            {Subject::ALL.into_iter().map(|s| {
                let has = content::course(year, s).is_some();
                view! {
                    <a class="card big" class:soon=!has href=href(year, s, "")>
                        <span class="icon">{s.icon()}</span>
                        <b>{s.name()}</b>
                        {(!has).then(|| view! { <small>"قريبًا"</small> })}
                    </a>
                }
            }).collect_view()}
        </div>
    }
}

fn soon() -> AnyView {
    view! {
        <div class="panel center">
            <p class="big-emoji">"🚧"</p>
            <p>"هذا الجزء قيد الإعداد، وسيُضاف قريبًا إن شاء الله."</p>
        </div>
    }
    .into_any()
}

#[component]
fn CoursePage(year: u8, subject: Subject) -> impl IntoView {
    let Some(c) = content::course(year, subject) else {
        return view! { <h2>{subject.name()} " — " {year_name(year)}</h2> {soon()} }.into_any();
    };
    let terms = [1u8, 2, 3];
    view! {
        <h2>{subject.name()} " — " {year_name(year)}</h2>
        <div class="row">
            <a class="btn" href=href(year, subject, "tests")>"📝 الفروض والاختبارات"</a>
            <a class="btn gold" href=href(year, subject, "games")>"🎮 الألعاب"</a>
        </div>
        {terms.into_iter().map(|t| {
            let units: Vec<&'static Unit> = c.units.iter().filter(|u| u.term == t).collect();
            (!units.is_empty()).then(|| view! {
                <h3 class="term">{term_name(t)}</h3>
                <div class="list">
                    {units.into_iter().map(|u| unit_card(year, subject, u)).collect_view()}
                </div>
            })
        }).collect_view()}
    }
    .into_any()
}

fn term_name(t: u8) -> &'static str {
    match t {
        1 => "الفصل الأول",
        2 => "الفصل الثاني",
        _ => "الفصل الثالث",
    }
}

fn unit_card(year: u8, subject: Subject, u: &'static Unit) -> impl IntoView {
    let total = u.lessons.len();
    let done = move || store().0.with(|p| u.lessons.iter().filter(|l| p.done.contains(&l.id)).count());
    view! {
        <a class="item" class:soon=!u.ready href=href(year, subject, &format!("u/{}", u.id))>
            <div>
                <b class="ct">{u.title.clone()}</b>
                <small>{u.domain.clone()} " • " {total} " دروس"</small>
            </div>
            {if u.ready {
                view! { <span class="badge">{done} "/" {total}</span> }.into_any()
            } else {
                view! { <span class="badge muted">"قريبًا"</span> }.into_any()
            }}
        </a>
    }
}

#[component]
fn UnitPage(year: u8, subject: Subject, id: String) -> impl IntoView {
    let Some(u) = content::find_unit(year, subject, &id) else { return soon() };
    let best = move || store().0.with(|p| p.best.get(&format!("quiz:{}", u.id)).copied());
    view! {
        <h2 class="ct">{u.title.clone()}</h2>
        <p class="muted">{u.domain.clone()} " • " {term_name(u.term)}</p>
        {(!u.ready).then(|| view! {
            <div class="panel note">"هذا المقطع قيد الإعداد: العناوين جاهزة والمحتوى سيُضاف قريبًا."</div>
        })}
        <div class="list">
            {u.lessons.iter().enumerate().map(|(i, l)| {
                let lid = l.id.clone();
                let done = move || store().0.with(|p| p.done.contains(&lid));
                view! {
                    <a class="item" class:soon=!u.ready href=href(year, subject, &format!("l/{}", l.id))>
                        <div><small>"الدرس " {i + 1}</small><b class="ct">{l.title.clone()}</b></div>
                        <span class="check">{move || if done() { "✅" } else { "" }}</span>
                    </a>
                }
            }).collect_view()}
        </div>
        {u.ready.then(|| view! {
            <div class="row">
                <a class="btn" href=href(year, subject, &format!("q/{}", u.id))>
                    "🎯 اختبر نفسك (" {u.questions.len()} " سؤالًا)"
                </a>
            </div>
            <p class="muted center">{move || best().map(|b| format!("أفضل نتيجة لك: {b}/20"))}</p>
        })}
        {u.integration.as_ref().map(|e| view! {
            <h3>"🧩 وضعية إدماجية"</h3>
            <ExerciseView ex=e.clone() n=1/>
        })}
    }
    .into_any()
}

#[component]
fn LessonPage(year: u8, subject: Subject, id: String) -> impl IntoView {
    let found = content::course(year, subject).and_then(|c| {
        c.units.iter().find_map(|u| u.lessons.iter().position(|l| l.id == id).map(|i| (u, i)))
    });
    let Some((u, i)) = found else { return soon() };
    let l = &u.lessons[i];
    if l.body.trim().is_empty() {
        return view! { <h2>{l.title.clone()}</h2> {soon()} }.into_any();
    }
    let lid = l.id.clone();
    let done = {
        let lid = lid.clone();
        Signal::derive(move || store().0.with(|p| p.done.contains(&lid)))
    };
    let mark = move |_| {
        let lid = lid.clone();
        store().update(move |p| {
            if p.done.insert(lid) {
                p.points += 5;
            }
        })
    };
    let next = u.lessons.get(i + 1).map(|n| (n.id.clone(), n.title.clone()));
    view! {
        <p class="muted">{u.title.clone()} " • الدرس " {i + 1}</p>
        <h2 class="ct">{l.title.clone()}</h2>
        <article class="panel lesson" inner_html=render(&l.body)></article>
        {(!l.exercises.is_empty()).then(|| view! {
            <h3>"✏️ تمارين مقترحة"</h3>
            {l.exercises.iter().enumerate().map(|(k, e)| view! { <ExerciseView ex=e.clone() n=k + 1/> }).collect_view()}
        })}
        <div class="row">
            <button class="btn" class:done=done on:click=mark disabled=done>
                {move || if done.get() { "✅ أنهيت هذا الدرس" } else { "أنهيت الدرس (+5 ⭐)" }}
            </button>
            {next.map(|(nid, nt)| view! {
                <a class="btn alt" href=href(year, subject, &format!("l/{nid}"))>"الدرس التالي: " {nt}</a>
            })}
        </div>
    }
    .into_any()
}

#[component]
fn ExerciseView(ex: Exercise, n: usize) -> impl IntoView {
    let shown = RwSignal::new(false);
    let stars = "★".repeat(ex.level.clamp(1, 3) as usize);
    let sol = render(&ex.solution);
    view! {
        <div class="panel exercise">
            <div class="ex-head"><b>"التمرين " {n}</b><span class="level" title="درجة الصعوبة">{stars}</span></div>
            <div inner_html=render(&ex.statement)></div>
            <button class="btn alt small" on:click=move |_| shown.update(|s| *s = !*s)>
                {move || if shown.get() { "إخفاء الحل" } else { "عرض الحل" }}
            </button>
            <Show when=move || shown.get()>
                <div class="solution" inner_html=sol.clone()></div>
            </Show>
        </div>
    }
}

#[component]
fn TestsPage(year: u8, subject: Subject) -> impl IntoView {
    let Some(c) = content::course(year, subject) else { return soon() };
    view! {
        <h2>"الفروض والاختبارات"</h2>
        <p class="muted">"نماذج مقترحة على المنهاج، مع سلّم التنقيط والحل."</p>
        {[1u8, 2, 3].into_iter().map(|term| {
            let tests: Vec<&'static Test> = c.tests.iter().filter(|t| t.term == term).collect();
            (!tests.is_empty()).then(|| view! {
                <h3 class="term">{term_name(term)} " (" {tests.len()} " نماذج)"</h3>
                <div class="list">
                    {tests.into_iter().map(|t| view! {
                        <a class="item" href=href(year, subject, &format!("t/{}", t.id))>
                            <div><b class="ct">{t.title.clone()}</b><small>{t.kind.clone()} " • المدة: " {t.duration.clone()}</small></div>
                            <span class="badge">"20 ن"</span>
                        </a>
                    }).collect_view()}
                </div>
            })
        }).collect_view()}
    }
    .into_any()
}

#[component]
fn TestPage(year: u8, subject: Subject, id: String) -> impl IntoView {
    let Some(t): Option<&'static Test> = content::course(year, subject).and_then(|c| c.tests.iter().find(|t| t.id == id))
    else {
        return soon();
    };
    let show = RwSignal::new(false);
    view! {
        <h2 class="ct">{t.title.clone()}</h2>
        <p class="muted">{t.kind.clone()} " • " {term_name(t.term)} " • المدة: " {t.duration.clone()}</p>
        {t.parts.iter().enumerate().map(|(i, p)| {
            let sol = render(&p.solution);
            view! {
                <div class="panel exercise">
                    <div class="ex-head"><b>"التمرين " {i + 1}</b><span class="badge">{fmt_points(p.points)} " ن"</span></div>
                    <div inner_html=render(&p.statement)></div>
                    <Show when=move || show.get()>
                        <div class="solution" inner_html=sol.clone()></div>
                    </Show>
                </div>
            }
        }).collect_view()}
        <div class="row">
            <button class="btn" on:click=move |_| show.update(|s| *s = !*s)>
                {move || if show.get() { "إخفاء التصحيح" } else { "عرض التصحيح وسلّم التنقيط" }}
            </button>
        </div>
    }
    .into_any()
}

fn fmt_points(p: f32) -> String {
    let s = format!("{p}");
    s.replace('.', ",")
}

// ------------------------------------------------------------------ الأسئلة والألعاب

#[derive(Clone, Copy, PartialEq)]
enum Mode {
    /// عدد محدد من الأسئلة، والنتيجة على 20
    Normal,
    /// سباق مع الوقت (بالثواني)، ونقطة لكل جواب صحيح
    Timed(u32),
    /// ثلاث فرص: تنتهي اللعبة عند الخطأ الثالث
    Lives,
}

type Source = Arc<dyn Fn(usize) -> Option<Question> + Send + Sync>;

/// يخلط اختيارات سؤال متعدد الاختيارات حتى لا يكون الجواب الصحيح في الموضع نفسه دائمًا
fn shuffle_choices(q: Question, r: &mut Rng) -> Question {
    match q {
        Question::Mcq { q, choices, answer, explain } => {
            let mut idx: Vec<usize> = (0..choices.len()).collect();
            r.shuffle(&mut idx);
            let answer = idx.iter().position(|&i| i == answer).unwrap_or(0);
            let choices = idx.iter().map(|&i| choices[i].clone()).collect();
            Question::Mcq { q, choices, answer, explain }
        }
        other => other,
    }
}

#[component]
fn UnitQuiz(year: u8, subject: Subject, id: String) -> impl IntoView {
    let Some(u) = content::find_unit(year, subject, &id) else { return soon() };
    let mut rng = Rng::from_js();
    let mut qs: Vec<Question> = u.questions.iter().cloned().map(|q| shuffle_choices(q, &mut rng)).collect();
    rng.shuffle(&mut qs);
    let total = qs.len();
    let src: Source = Arc::new(move |i| qs.get(i).cloned());
    view! {
        <h2>"🎯 اختبر نفسك"</h2>
        <p class="muted">{u.title.clone()}</p>
        <Player source=src mode=Mode::Normal total=total key=format!("quiz:{}", u.id)/>
    }
    .into_any()
}

struct GameInfo {
    id: &'static str,
    icon: &'static str,
    name: &'static str,
    desc: &'static str,
}

const GAMES: &[GameInfo] = &[
    GameInfo { id: "race", icon: "⏱️", name: "سباق الحساب", desc: "أجب عن أكبر عدد من الأسئلة في 90 ثانية." },
    GameInfo { id: "lives", icon: "❤️", name: "ثلاث فرص", desc: "أسئلة من كل الدروس، واللعبة تنتهي عند الخطأ الثالث." },
    GameInfo { id: "tf", icon: "⚖️", name: "صح أم خطأ", desc: "قرّر بسرعة: هل العبارة صحيحة أم خاطئة؟ (60 ثانية)" },
];

#[component]
fn GamesPage(year: u8, subject: Subject) -> impl IntoView {
    if content::course(year, subject).is_none() {
        return soon();
    }
    let best = |id: &str| {
        let k = format!("game:{year}:{}:{id}", subject.slug());
        move || store().0.with(|p| p.best.get(&k).copied().unwrap_or(0))
    };
    view! {
        <h2>"🎮 الألعاب"</h2>
        <div class="list">
            {GAMES.iter().map(|g| view! {
                <a class="item game" href=href(year, subject, &format!("g/{}", g.id))>
                    <span class="icon">{g.icon}</span>
                    <div><b>{g.name}</b><small>{g.desc}</small></div>
                    <span class="badge">"🏆 " {best(g.id)}</span>
                </a>
            }).collect_view()}
        </div>
    }
    .into_any()
}

/// كل أسئلة المقاطع الجاهزة في المادة
fn content_pool(c: &Course, only_tf: bool) -> Vec<Question> {
    c.units
        .iter()
        .filter(|u| u.ready)
        .flat_map(|u| u.questions.iter().cloned())
        .filter(|q| !only_tf || matches!(q, Question::Tf { .. }))
        .collect()
}

#[component]
fn GamePage(year: u8, subject: Subject, id: String) -> impl IntoView {
    let Some(c) = content::course(year, subject) else { return soon() };
    let Some(g) = GAMES.iter().find(|g| g.id == id) else { return soon() };
    let key = format!("game:{year}:{}:{}", subject.slug(), g.id);
    let is_math = subject == Subject::Math && year == 1;
    let rng = Arc::new(Mutex::new(Rng::from_js()));
    let (src, mode): (Source, Mode) = match g.id {
        "race" => {
            let pool = content_pool(c, false);
            let rng = rng.clone();
            let s: Source = Arc::new(move |_| {
                let mut r = rng.lock().unwrap();
                if is_math && (pool.is_empty() || r.range(0, 3) > 0) {
                    Some(gen::random_question(&mut r))
                } else {
                    {
                    let q = pool.get(r.range(0, pool.len() as i64 - 1) as usize).cloned();
                    q.map(|q| shuffle_choices(q, &mut r))
                }
                }
            });
            (s, Mode::Timed(90))
        }
        "tf" => {
            let pool = content_pool(c, true);
            let rng = rng.clone();
            let s: Source = Arc::new(move |_| {
                let mut r = rng.lock().unwrap();
                if is_math && (pool.is_empty() || r.range(0, 1) == 0) {
                    Some(gen::divisibility(&mut r))
                } else {
                    {
                    let q = pool.get(r.range(0, pool.len() as i64 - 1) as usize).cloned();
                    q.map(|q| shuffle_choices(q, &mut r))
                }
                }
            });
            (s, Mode::Timed(60))
        }
        _ => {
            let mut pool = content_pool(c, false);
            {
                let mut r = rng.lock().unwrap();
                r.shuffle(&mut pool);
                pool = pool.into_iter().map(|q| shuffle_choices(q, &mut r)).collect();
            }
            let rng = rng.clone();
            let s: Source = Arc::new(move |i| {
                // يتناوب بين أسئلة الدروس والأسئلة المولّدة
                if is_math && (i % 2 == 1 || i / 2 >= pool.len()) {
                    Some(gen::random_question(&mut rng.lock().unwrap()))
                } else if is_math {
                    pool.get(i / 2).cloned().or_else(|| pool.get(i % pool.len().max(1)).cloned())
                } else {
                    pool.get(i % pool.len().max(1)).cloned()
                }
            });
            (s, Mode::Lives)
        }
    };
    view! {
        <h2>{g.icon} " " {g.name}</h2>
        <p class="muted">{g.desc}</p>
        <Player source=src mode=mode total=0 key=key/>
    }
    .into_any()
}

#[derive(Clone, PartialEq)]
enum Feedback {
    None,
    Right(String),
    Wrong(String),
}

/// مشغّل الأسئلة المشترك بين «اختبر نفسك» والألعاب
#[component]
fn Player(source: Source, mode: Mode, total: usize, key: String) -> impl IntoView {
    let started = RwSignal::new(mode == Mode::Normal);
    let idx = RwSignal::new(0usize);
    let correct = RwSignal::new(0u32);
    let wrong = RwSignal::new(0u32);
    let feedback = RwSignal::new(Feedback::None);
    let finished = RwSignal::new(false);
    let record = RwSignal::new(false);
    let input = RwSignal::new(String::new());
    let time_left = RwSignal::new(match mode {
        Mode::Timed(s) => s,
        _ => 0,
    });
    let first = source(0);
    let current = RwSignal::new(first);

    let key2 = key.clone();
    let finish = move || {
        // قد يُستدعى من مؤقّت بعد مغادرة الصفحة: إذا أُتلفت الإشارات نتجاهله
        if finished.try_get_untracked().unwrap_or(true) {
            return;
        }
        finished.set(true);
        let c = correct.get_untracked();
        let score = match mode {
            Mode::Normal if total > 0 => ((c as f32 / total as f32) * 20.0).round() as u32,
            _ => c,
        };
        let k = key2.clone();
        store().update(|p| {
            p.points += c;
            record.set(p.record(&k, score));
        });
    };

    // مؤقّت الألعاب المحدودة بالوقت
    if let Mode::Timed(_) = mode {
        let finish = finish.clone();
        if let Ok(h) = set_interval_with_handle(
            move || {
                if !started.try_get_untracked().unwrap_or(false) || finished.try_get_untracked().unwrap_or(true) {
                    return;
                }
                let t = time_left.get_untracked();
                if t <= 1 {
                    time_left.set(0);
                    finish();
                } else {
                    time_left.set(t - 1);
                }
            },
            Duration::from_secs(1),
        ) {
            on_cleanup(move || h.clear());
        }
    }

    let src = source.clone();
    let advance = {
        let finish = finish.clone();
        move || {
            if finished.try_get_untracked().unwrap_or(true) {
                return;
            }
            feedback.set(Feedback::None);
            input.set(String::new());
            let n = idx.get_untracked() + 1;
            if mode == Mode::Lives && wrong.get_untracked() >= 3 {
                return finish();
            }
            match src(n) {
                Some(q) if !(mode == Mode::Normal && n >= total) => {
                    idx.set(n);
                    current.set(Some(q));
                }
                _ => finish(),
            }
        }
    };

    let answer = {
        let finish = finish.clone();
        let advance = advance.clone();
        move |ok: bool| {
            if feedback.get_untracked() != Feedback::None || finished.get_untracked() {
                return;
            }
            let exp = current.with_untracked(|q| q.as_ref().map(|q| q.explain().to_string()).unwrap_or_default());
            if ok {
                correct.update(|c| *c += 1);
            } else {
                wrong.update(|w| *w += 1);
            }
            feedback.set(if ok { Feedback::Right(exp) } else { Feedback::Wrong(exp) });
            // في الألعاب السريعة: الجواب الصحيح ينتقل تلقائيًا
            if matches!(mode, Mode::Timed(_)) && ok {
                let advance = advance.clone();
                set_timeout(move || advance(), Duration::from_millis(450));
            }
            if mode == Mode::Lives && wrong.get_untracked() >= 3 {
                let finish = finish.clone();
                set_timeout(move || finish(), Duration::from_millis(1200));
            }
        }
    };

    let restart = move |_| {
        // إعادة تحميل الصفحة نفسها تبدأ لعبة جديدة بأسئلة جديدة
        let _ = window().location().reload();
    };

    let header = move || {
        let n = idx.get() + 1;
        match mode {
            Mode::Normal => format!("السؤال {n} من {total} • ✅ {}", correct.get()),
            Mode::Timed(_) => format!("⏱️ {} ثانية • ✅ {}", time_left.get(), correct.get()),
            Mode::Lives => format!(
                "{}{} • ✅ {}",
                "❤️".repeat(3usize.saturating_sub(wrong.get() as usize)),
                "🤍".repeat((wrong.get() as usize).min(3)),
                correct.get()
            ),
        }
    };

    view! {
        <Show when=move || !started.get() && !finished.get()>
            <div class="panel center">
                <p>"هل أنت مستعد؟"</p>
                <button class="btn gold big" on:click=move |_| started.set(true)>"ابدأ"</button>
            </div>
        </Show>
        <Show when=move || started.get() && !finished.get()>
            <div class="panel quiz">
                <div class="quiz-head">{header}</div>
                {
                    let answer = answer.clone();
                    let advance = advance.clone();
                    move || current.get().map(|q| question_view(q, answer.clone(), advance.clone(), feedback, input, mode))
                }
            </div>
        </Show>
        <Show when=move || finished.get()>
            <div class="panel center result">
                {move || {
                    let c = correct.get();
                    let line = match mode {
                        Mode::Normal => {
                            let s = if total > 0 { ((c as f32 / total as f32) * 20.0).round() as u32 } else { 0 };
                            format!("نتيجتك: {s}/20 ({c} من {total})")
                        }
                        _ => format!("أجبت إجابة صحيحة عن {c} سؤالًا"),
                    };
                    view! {
                        <p class="big-emoji">{if c == 0 { "💪" } else if record.get() { "🏆" } else { "🎉" }}</p>
                        <p class="score">{line}</p>
                        {record.get().then(|| view! { <p class="gold-text">"رقم قياسي جديد!"</p> })}
                        <p class="muted">"+" {c} " ⭐"</p>
                    }
                }}
                <div class="row">
                    <button class="btn" on:click=restart>"العب مرة أخرى"</button>
                    <button class="btn alt" on:click=|_| go_back()>"رجوع"</button>
                </div>
            </div>
        </Show>
    }
}

fn question_view(
    q: Question,
    answer: impl Fn(bool) + Clone + Send + Sync + 'static,
    advance: impl Fn() + Clone + Send + Sync + 'static,
    feedback: RwSignal<Feedback>,
    input: RwSignal<String>,
    mode: Mode,
) -> AnyView {
    let answered = move || feedback.get() != Feedback::None;
    let body = match q.clone() {
        Question::Mcq { choices, answer: right, .. } => {
            let picked = RwSignal::new(None::<usize>);
            view! {
                <div class="answers">
                    {choices.into_iter().enumerate().map(|(i, c)| {
                        let answer = answer.clone();
                        view! {
                            <button class="answer"
                                class:right=move || answered() && i == right
                                class:wrong=move || answered() && picked.get() == Some(i) && i != right
                                disabled=answered
                                on:click=move |_| { picked.set(Some(i)); answer(i == right) }
                                inner_html=inline(&c)>
                            </button>
                        }
                    }).collect_view()}
                </div>
            }
            .into_any()
        }
        Question::Tf { answer: right, .. } => {
            let picked = RwSignal::new(None::<bool>);
            let opt = move |v: bool, label: &'static str| {
                let answer = answer.clone();
                view! {
                    <button class="answer tf"
                        class:right=move || answered() && v == right
                        class:wrong=move || answered() && picked.get() == Some(v) && v != right
                        disabled=answered
                        on:click=move |_| { picked.set(Some(v)); answer(v == right) }>
                        {label}
                    </button>
                }
            };
            view! { <div class="answers two">{opt(true, "✔ صحيح")}{opt(false, "✘ خطأ")}</div> }.into_any()
        }
        Question::Num { answer: right, unit, .. } => {
            let submit = {
                let answer = answer.clone();
                move || {
                    if !input.get_untracked().trim().is_empty() {
                        answer(check_num(right, &input.get_untracked()))
                    }
                }
            };
            let submit2 = submit.clone();
            view! {
                <form class="num-answer" on:submit=move |ev| { ev.prevent_default(); submit() }>
                    <input type="text" inputmode="decimal" autocomplete="off" placeholder="اكتب الجواب"
                        prop:value=move || input.get()
                        on:input=move |ev| input.set(event_target_value(&ev))
                        disabled=answered/>
                    {(!unit.is_empty()).then(|| view! { <span class="unit">{unit.clone()}</span> })}
                    <button class="btn" type="button" disabled=answered on:click=move |_| submit2()>"تحقّق"</button>
                </form>
                <Show when=move || matches!(feedback.get(), Feedback::Wrong(_))>
                    <p class="muted">"الجواب الصحيح: " <bdi dir="ltr">{gen::fmt_milli((right * 1000.0).round() as i64)}</bdi></p>
                </Show>
            }
            .into_any()
        }
    };
    view! {
        <div class="question" inner_html=inline(q.text())></div>
        {body}
        {move || match feedback.get() {
            Feedback::None => None,
            f => {
                let (cls, title, exp) = match f {
                    Feedback::Right(e) => ("fb right", "✅ إجابة صحيحة", e),
                    Feedback::Wrong(e) => ("fb wrong", "❌ إجابة خاطئة", e),
                    Feedback::None => unreachable!(),
                };
                let ok = cls == "fb right";
                // في الألعاب السريعة ينتقل الجواب الصحيح وحده
                let auto = matches!(mode, Mode::Timed(_)) && ok;
                let advance = advance.clone();
                Some(view! {
                    <div class=cls>
                        <b>{title}</b>
                        {(!exp.is_empty()).then(|| view! { <div inner_html=render(&exp)></div> })}
                        {(!auto).then(|| view! {
                            <button class="btn small" on:click=move |_| advance()>"التالي ←"</button>
                        })}
                    </div>
                })
            }
        }}
    }
    .into_any()
}
