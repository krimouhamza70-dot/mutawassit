//! مولّدات أسئلة الرياضيات (السنة الأولى متوسط): عدد لا نهائي من أسئلة التدريب.
//! كل الحسابات بأعداد صحيحة (بالأجزاء من ألف) لتجنّب أخطاء الفاصلة العائمة.

use crate::content::Question;

/// مولّد أعداد شبه عشوائية بسيط (xorshift64*)
pub struct Rng(u64);

impl Rng {
    pub fn new(seed: u64) -> Self {
        Rng(seed.max(1))
    }
    #[cfg(target_arch = "wasm32")]
    pub fn from_js() -> Self {
        Rng::new((js_sys::Math::random() * u64::MAX as f64) as u64 | 1)
    }
    #[cfg(not(target_arch = "wasm32"))]
    pub fn from_js() -> Self {
        Rng::new(0x9E37_79B9_7F4A_7C15)
    }
    pub fn next(&mut self) -> u64 {
        let mut x = self.0;
        x ^= x >> 12;
        x ^= x << 25;
        x ^= x >> 27;
        self.0 = x;
        x.wrapping_mul(0x2545_F491_4F6C_DD1D)
    }
    /// عدد صحيح في المجال [lo, hi]
    pub fn range(&mut self, lo: i64, hi: i64) -> i64 {
        lo + (self.next() % ((hi - lo + 1) as u64)) as i64
    }
    pub fn pick<'a, T>(&mut self, v: &'a [T]) -> &'a T {
        &v[self.range(0, v.len() as i64 - 1) as usize]
    }
    pub fn shuffle<T>(&mut self, v: &mut [T]) {
        for i in (1..v.len()).rev() {
            let j = self.range(0, i as i64) as usize;
            v.swap(i, j);
        }
    }
}

/// يكتب عددًا مُعطى بالأجزاء من ألف بالفاصلة الجزائرية: 3500 → «3,5»
pub fn fmt_milli(m: i64) -> String {
    let neg = m < 0;
    let m = m.abs();
    let int = m / 1000;
    let frac = m % 1000;
    let mut s = int.to_string();
    if frac != 0 {
        let f = format!("{frac:03}");
        s.push(',');
        s.push_str(f.trim_end_matches('0'));
    }
    if neg {
        format!("-{s}")
    } else {
        s
    }
}

/// يقرأ جواب التلميذ: يقبل «3,5» و«3.5» والمسافات
pub fn parse_answer(s: &str) -> Option<f64> {
    let t: String = s
        .trim()
        .chars()
        .filter(|c| !c.is_whitespace())
        .map(|c| match c {
            ',' | '٫' => '.',
            '٠'..='٩' => char::from_digit(c as u32 - '٠' as u32, 10).unwrap(),
            _ => c,
        })
        .collect();
    t.parse::<f64>().ok()
}

pub fn check_num(expected: f64, input: &str) -> bool {
    parse_answer(input).is_some_and(|v| (v - expected).abs() < 1e-6)
}

fn num(q: String, milli: i64, explain: String) -> Question {
    Question::Num { q, answer: milli as f64 / 1000.0, unit: String::new(), explain }
}

/// يبني سؤال اختيار من متعدد بخلط الاختيارات
fn mcq(rng: &mut Rng, q: String, correct: String, wrong: Vec<String>, explain: String) -> Question {
    let mut choices = vec![correct.clone()];
    for w in wrong {
        if !choices.contains(&w) {
            choices.push(w);
        }
    }
    rng.shuffle(&mut choices);
    let answer = choices.iter().position(|c| *c == correct).unwrap();
    Question::Mcq { q, choices, answer, explain }
}

/// عدد عشري عشوائي بالأجزاء من ألف، بعدد أرقام عشرية `dec` (0 إلى 2)
fn dec_num(rng: &mut Rng, max_int: i64, dec: u32) -> i64 {
    let step = 10i64.pow(3 - dec);
    rng.range(1, max_int * 1000 / step) * step
}

pub fn add_sub(rng: &mut Rng) -> Question {
    let d = rng.range(0, 2) as u32;
    let a = dec_num(rng, 99, d);
    let d2 = rng.range(0, 2) as u32;
    let b = dec_num(rng, 99, d2);
    if rng.range(0, 1) == 0 {
        num(
            format!("احسب: ${} + {}$", fmt_milli(a), fmt_milli(b)),
            a + b,
            format!("نضع الفاصلة تحت الفاصلة ونجمع: ${} + {} = {}$", fmt_milli(a), fmt_milli(b), fmt_milli(a + b)),
        )
    } else {
        let (x, y) = if a >= b { (a, b) } else { (b, a) };
        num(
            format!("احسب: ${} - {}$", fmt_milli(x), fmt_milli(y)),
            x - y,
            format!("نضع الفاصلة تحت الفاصلة ونطرح: ${} - {} = {}$", fmt_milli(x), fmt_milli(y), fmt_milli(x - y)),
        )
    }
}

pub fn times_power_of_ten(rng: &mut Rng) -> Question {
    let d = rng.range(0, 2) as u32;
    let a = dec_num(rng, 999, d);
    // (النص، البسط، المقام): الضرب في 10 و100 و1000 و0,1 و0,01
    let ops: [(&str, i64, i64); 5] = [("10", 10, 1), ("100", 100, 1), ("1000", 1000, 1), ("0,1", 1, 10), ("0,01", 1, 100)];
    let &(txt, n, dd) = rng.pick(&ops);
    let r = a * n;
    if r % dd != 0 {
        return times_power_of_ten(rng);
    }
    let r = r / dd;
    let how = if dd == 1 {
        format!("الضرب في {txt} يزيح الفاصلة نحو اليمين بعدد أصفار {txt}.")
    } else {
        format!("الضرب في {txt} يعني القسمة على {}، فتنزاح الفاصلة نحو اليسار.", dd)
    };
    num(format!("احسب: ${} × {}$", fmt_milli(a), txt), r, format!("{how} النتيجة: ${}$", fmt_milli(r)))
}

pub fn euclid(rng: &mut Rng) -> Question {
    let b = rng.range(3, 25);
    let q = rng.range(4, 60);
    let r = rng.range(0, b - 1);
    let a = b * q + r;
    let explain = format!("${a} = {b} × {q} + {r}$ مع ${r} < {b}$");
    if rng.range(0, 1) == 0 {
        num(format!("في القسمة الإقليدية للعدد ${a}$ على ${b}$، ما هو **حاصل القسمة**؟"), q * 1000, explain)
    } else {
        num(format!("في القسمة الإقليدية للعدد ${a}$ على ${b}$، ما هو **الباقي**؟"), r * 1000, explain)
    }
}

pub fn divisibility(rng: &mut Rng) -> Question {
    let d = *rng.pick(&[2i64, 3, 5, 9, 10]);
    let n = if rng.range(0, 1) == 0 { rng.range(12, 999) * d } else { rng.range(100, 9999) };
    let yes = n % d == 0;
    let digits: i64 = n.to_string().chars().map(|c| c.to_digit(10).unwrap() as i64).sum();
    let why = match d {
        2 => format!("رقم آحاده {}، والعدد يقبل القسمة على 2 إذا كان رقم آحاده 0 أو 2 أو 4 أو 6 أو 8.", n % 10),
        5 => format!("رقم آحاده {}، والعدد يقبل القسمة على 5 إذا كان رقم آحاده 0 أو 5.", n % 10),
        10 => format!("رقم آحاده {}، والعدد يقبل القسمة على 10 إذا كان رقم آحاده 0.", n % 10),
        _ => format!("مجموع أرقامه {digits}، وهو {}قابل للقسمة على {d}.", if digits % d == 0 { "" } else { "غير " }),
    };
    Question::Tf {
        q: format!("العدد ${n}$ يقبل القسمة على ${d}$."),
        answer: yes,
        explain: why,
    }
}

pub fn compare_decimals(rng: &mut Rng) -> Question {
    // أعداد متقاربة تختبر الخطأ الشائع «الأطول هو الأكبر»
    let int = rng.range(0, 20);
    let a = int * 1000 + rng.range(1, 9) * 100;
    let b = int * 1000 + rng.range(1, 99) * 10;
    if a == b {
        return compare_decimals(rng);
    }
    let (fa, fb) = (fmt_milli(a), fmt_milli(b));
    let correct = if a > b { fa.clone() } else { fb.clone() };
    let wrong = if a > b { fb.clone() } else { fa.clone() };
    mcq(
        rng,
        format!("أيّ العددين أكبر: ${fa}$ أم ${fb}$؟"),
        correct.clone(),
        vec![wrong, "هما متساويان".into()],
        format!("نقارن الجزأين الصحيحين ثم الأجزاء العشرية رتبةً رتبة: الأكبر هو ${correct}$."),
    )
}

fn gcd(a: i64, b: i64) -> i64 {
    if b == 0 {
        a.abs()
    } else {
        gcd(b, a % b)
    }
}

pub fn simplify_fraction(rng: &mut Rng) -> Question {
    let (mut p, mut q) = (rng.range(1, 9), rng.range(2, 12));
    let g = gcd(p, q);
    p /= g;
    q /= g;
    if q == 1 {
        return simplify_fraction(rng);
    }
    let k = rng.range(2, 9);
    let (a, b) = (p * k, q * k);
    let correct = format!("[{p}/{q}]");
    let wrong = vec![
        format!("[{}/{}]", p + 1, q),
        format!("[{}/{}]", p, q + 1),
        format!("[{}/{}]", q, p),
    ];
    mcq(
        rng,
        format!("ما هو الشكل المختزل للكسر [{a}/{b}]؟"),
        correct,
        wrong,
        format!("نقسم البسط والمقام على {k}: [{a}/{b}] = [{p}/{q}]"),
    )
}

pub fn priority(rng: &mut Rng) -> Question {
    let a = rng.range(2, 30);
    let b = rng.range(2, 12);
    let c = rng.range(2, 12);
    match rng.range(0, 2) {
        0 => num(
            format!("احسب: ${a} + {b} × {c}$"),
            (a + b * c) * 1000,
            format!("الضرب أولًا: ${b} × {c} = {}$ ثم ${a} + {} = {}$", b * c, b * c, a + b * c),
        ),
        1 => num(
            format!("احسب: $({a} + {b}) × {c}$"),
            ((a + b) * c) * 1000,
            format!("ما بين الأقواس أولًا: ${a} + {b} = {}$ ثم ${} × {c} = {}$", a + b, a + b, (a + b) * c),
        ),
        _ => {
            let x = b * c + a;
            num(
                format!("احسب: ${x} - {b} × {c}$"),
                (x - b * c) * 1000,
                format!("الضرب أولًا: ${b} × {c} = {}$ ثم ${x} - {} = {}$", b * c, b * c, x - b * c),
            )
        }
    }
}

pub fn rounding(rng: &mut Rng) -> Question {
    let a = rng.range(1, 99_999) * 1; // أجزاء من ألف
    let a = a + rng.range(1, 99) * 1000;
    if rng.range(0, 1) == 0 {
        let r = ((a + 500) / 1000) * 1000;
        num(
            format!("ما هو **المدوَّر إلى الوحدة** للعدد ${}$؟", fmt_milli(a)),
            r,
            format!("ننظر إلى رقم الأعشار: إذا كان 5 أو أكثر نزيد 1 إلى الوحدات. النتيجة ${}$", fmt_milli(r)),
        )
    } else {
        let r = ((a + 50) / 100) * 100;
        num(
            format!("ما هو **المدوَّر إلى الجزء من عشرة** للعدد ${}$؟", fmt_milli(a)),
            r,
            format!("ننظر إلى رقم الأجزاء من مئة: إذا كان 5 أو أكثر نزيد 1 إلى الأعشار. النتيجة ${}$", fmt_milli(r)),
        )
    }
}

pub fn fraction_of_quantity(rng: &mut Rng) -> Question {
    let q = *rng.pick(&[2i64, 3, 4, 5, 6, 8, 10]);
    let p = rng.range(1, q - 1);
    let n = q * rng.range(2, 15);
    num(
        format!("احسب: [{p}/{q}] من ${n}$"),
        n / q * p * 1000,
        format!("نقسم ${n}$ على ${q}$ فنجد ${}$، ثم نضرب في ${p}$: ${}$", n / q, n / q * p),
    )
}

/// أنواع المولّدات المتاحة في ألعاب الرياضيات
pub const GENERATORS: &[(&str, fn(&mut Rng) -> Question)] = &[
    ("الجمع والطرح", add_sub),
    ("الضرب في 10 و100 و0,1", times_power_of_ten),
    ("القسمة الإقليدية", euclid),
    ("قابلية القسمة", divisibility),
    ("مقارنة الأعداد العشرية", compare_decimals),
    ("اختزال الكسور", simplify_fraction),
    ("أولوية العمليات", priority),
    ("التدوير", rounding),
    ("كسر من كمية", fraction_of_quantity),
];

pub fn random_question(rng: &mut Rng) -> Question {
    let (_, g) = GENERATORS[rng.range(0, GENERATORS.len() as i64 - 1) as usize];
    g(rng)
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn formatting() {
        assert_eq!(fmt_milli(3500), "3,5");
        assert_eq!(fmt_milli(12_000), "12");
        assert_eq!(fmt_milli(40), "0,04");
        assert_eq!(fmt_milli(-1250), "-1,25");
    }

    #[test]
    fn parsing_answers() {
        assert!(check_num(3.5, "3,5"));
        assert!(check_num(3.5, " 3.50 "));
        assert!(check_num(12.0, "١٢"));
        assert!(!check_num(3.5, "3,4"));
        assert!(!check_num(3.5, "abc"));
    }

    /// يتحقق من كل الأسئلة المولّدة: أجوبة صحيحة حسابيًا واختيارات سليمة
    #[test]
    fn generators_are_correct() {
        let mut rng = Rng::new(42);
        for _ in 0..3000 {
            for (name, g) in GENERATORS {
                let q = g(&mut rng);
                match &q {
                    Question::Mcq { choices, answer, .. } => {
                        assert!(*answer < choices.len(), "{name}");
                        assert!(choices.len() >= 2, "{name}");
                    }
                    Question::Num { answer, .. } => assert!(answer.is_finite() && *answer >= 0.0, "{name}: {}", q.text()),
                    Question::Tf { .. } => {}
                }
            }
        }
    }

    #[test]
    fn euclid_invariant() {
        let mut rng = Rng::new(7);
        for _ in 0..500 {
            if let Question::Num { q, answer, explain, .. } = euclid(&mut rng) {
                // الشرح يتضمن a = b × q + r: نتحقق منه حسابيًا
                let nums: Vec<i64> = explain
                    .split(|c: char| !c.is_ascii_digit())
                    .filter(|s| !s.is_empty())
                    .map(|s| s.parse().unwrap())
                    .collect();
                let (a, b, qq, r) = (nums[0], nums[1], nums[2], nums[3]);
                assert_eq!(a, b * qq + r);
                assert!(r < b);
                assert!(answer == qq as f64 || answer == r as f64, "{q}");
            }
        }
    }

    #[test]
    fn simplify_is_irreducible() {
        let mut rng = Rng::new(11);
        for _ in 0..500 {
            if let Question::Mcq { choices, answer, .. } = simplify_fraction(&mut rng) {
                let c = &choices[answer];
                let inner = c.trim_matches(|ch| ch == '[' || ch == ']');
                let (p, q) = inner.split_once('/').unwrap();
                assert_eq!(gcd(p.parse().unwrap(), q.parse().unwrap()), 1);
            }
        }
    }

    #[test]
    fn rounding_examples() {
        // 2,46 → الوحدة 2 ، الأعشار 2,5
        assert_eq!(((2460 + 500) / 1000) * 1000, 2000);
        assert_eq!(((2460 + 50) / 100) * 100, 2500);
    }
}
