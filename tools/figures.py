#!/usr/bin/env python3
"""يولّد src/figures.rs: أشكال هندسية SVG دقيقة (الزوايا محسوبة رياضيًا)."""
import math, pathlib

INK = "#13253a"; BLUE = "#1d6fb8"; GOLD = "#e0a21a"; RED = "#c43c32"; FILL = "#eaf3fc"

def f(x): return f"{x:.1f}".rstrip("0").rstrip(".")
def pt(cx, cy, r, deg):
    a = math.radians(deg); return (cx + r * math.cos(a), cy - r * math.sin(a))
def line(a, b, color=INK, w=2, dash=False):
    d = ' stroke-dasharray="6 5"' if dash else ""
    return f'<line x1="{f(a[0])}" y1="{f(a[1])}" x2="{f(b[0])}" y2="{f(b[1])}" stroke="{color}" stroke-width="{w}"{d}/>'
def text(p, s, size=15, color=INK, anchor="middle", bold=False):
    b = ' font-weight="bold"' if bold else ""
    return f'<text x="{f(p[0])}" y="{f(p[1])}" font-size="{size}" fill="{color}" text-anchor="{anchor}"{b}>{s}</text>'
def dot(p, color=INK): return f'<circle cx="{f(p[0])}" cy="{f(p[1])}" r="3.2" fill="{color}"/>'
def arc(c, r, a1, a2, color=BLUE, w=2):
    s, e = pt(*c, r, a1), pt(*c, r, a2)
    large = 1 if (a2 - a1) % 360 > 180 else 0
    return f'<path d="M{f(s[0])},{f(s[1])} A{r},{r} 0 {large} 0 {f(e[0])},{f(e[1])}" fill="none" stroke="{color}" stroke-width="{w}"/>'
def right_mark(v, a1, a2, s=12, color=BLUE):
    p1, p3 = pt(*v, s, a1), pt(*v, s, a2)
    p2 = (p1[0] + p3[0] - v[0], p1[1] + p3[1] - v[1])
    return f'<path d="M{f(p1[0])},{f(p1[1])} L{f(p2[0])},{f(p2[1])} L{f(p3[0])},{f(p3[1])}" fill="none" stroke="{color}" stroke-width="1.8"/>'
def tick(a, b, n=1, color=RED):
    """علامات التقايس على منتصف القطعة [ab]"""
    mx, my = (a[0] + b[0]) / 2, (a[1] + b[1]) / 2
    dx, dy = b[0] - a[0], b[1] - a[1]; L = math.hypot(dx, dy); ux, uy = dx / L, dy / L; nx, ny = -uy, ux
    out = []
    for i in range(n):
        o = (i - (n - 1) / 2) * 5
        cx, cy = mx + ux * o, my + uy * o
        out.append(line((cx + nx * 7, cy + ny * 7), (cx - nx * 7, cy - ny * 7), color, 2))
    return "".join(out)
def poly(ps, fill="none", color=INK, w=2):
    d = " ".join(f"{f(x)},{f(y)}" for x, y in ps)
    return f'<polygon points="{d}" fill="{fill}" stroke="{color}" stroke-width="{w}" stroke-linejoin="round"/>'
def svg(w, h, body):
    return (f'<svg viewBox="0 0 {w} {h}" xmlns="http://www.w3.org/2000/svg" font-family="DejaVu Sans, Arial, sans-serif" '
            f'role="img" direction="ltr">{body}</svg>')

figs = {}

# 1) زاوية: الرأس O والضلعان [OA) و [OB)
O = (50, 150); A = pt(*O, 210, 40); B = (300, 150)
figs["angle"] = svg(330, 180, line(O, B) + line(O, A) + arc(O, 55, 0, 40) +
    dot(O) + dot(pt(*O, 150, 40)) + dot((220, 150)) +
    text((O[0] - 14, O[1] + 18), "O", bold=True) + text(pt(*O, 168, 46), "A", bold=True) +
    text((220, 172), "B", bold=True) + text(pt(*O, 75, 20), "40°", 13, BLUE))

# 2) أنواع الزوايا
def angle_panel(ox, oy, deg, label, vx):
    v = (ox + vx, oy + 85); out = line(v, (ox + vx + (60 if deg > 90 else 85), oy + 85))
    if deg == 180:
        out = line((ox + 10, oy + 85), (ox + 150, oy + 85)) + arc(v, 22, 0, 180)
    else:
        out += line(v, pt(*v, 80, deg))
        out += right_mark(v, 0, 90, 13) if deg == 90 else arc(v, 24, 0, deg)
    out += dot(v) + text((ox + 80, oy + 118), label, 15, INK, bold=True) + text((ox + 80, oy + 136), f"{deg}°", 13, BLUE)
    return out
figs["angle_types"] = svg(340, 300,
    angle_panel(0, 0, 50, "حادة", 30) + angle_panel(170, 0, 90, "قائمة", 50) +
    angle_panel(0, 150, 130, "منفرجة", 95) + angle_panel(170, 150, 180, "مستقيمة", 80))

# 3) منصّف زاوية
O = (40, 215); a = 70
figs["bisector"] = svg(345, 240, line(O, pt(*O, 270, 0)) + line(O, pt(*O, 190, a)) +
    line(O, pt(*O, 260, a / 2), BLUE, 2, True) + arc(O, 60, 0, a / 2, GOLD, 2.5) + arc(O, 70, a / 2, a, GOLD, 2.5) +
    dot(O) + text((O[0] - 12, O[1] + 18), "O", bold=True) + text(pt(*O, 175, a + 6), "A", bold=True) +
    text(pt(*O, 280, -4), "B", bold=True) + text(pt(*O, 280, a / 2), "(d)", 14, BLUE) +
    text(pt(*O, 105, a / 4), "35°", 12, GOLD) + text(pt(*O, 108, 3 * a / 4), "35°", 12, GOLD))

# 4) نظير نقطة بالنسبة إلى مستقيم
A = (70, 95); A2 = (250, 95); H = (160, 95)
figs["symmetry_point"] = svg(320, 190, line((160, 15), (160, 180), BLUE, 2.5) + line(A, A2, INK, 1.6, True) +
    right_mark(H, 90, 0, 11) + tick(A, H, 2) + tick(H, A2, 2) + dot(A) + dot(A2) +
    text((A[0] - 6, A[1] - 12), "A", bold=True) + text((A2[0] + 6, A2[1] - 12), "A'", bold=True) +
    text((175, 30), "(d)", 14, BLUE) + text((H[0] - 12, H[1] + 22), "H", 13))

# 5) شكل متناظر (فراشة مبسّطة) مع محور التناظر
wing = [(160, 40), (95, 20), (55, 60), (85, 100), (60, 145), (110, 160), (160, 120)]
mirror = [(320 - x, y) for x, y in wing]
figs["symmetry_shape"] = svg(320, 180, poly(wing, FILL) + poly(mirror, FILL) + line((160, 8), (160, 172), BLUE, 2.5, True) +
    text((178, 20), "(Δ)", 14, BLUE))

# 6) المثلثات الخاصة
def tri(ps): return poly(ps, FILL)
iso = [(30, 150), (130, 150), (80, 40)]
r3 = math.sqrt(3) / 2 * 100; equi = [(170, 150), (270, 150), (220, 150 - r3)]
rt = [(320, 150), (420, 150), (320, 60)]
figs["triangles"] = svg(450, 200, tri(iso) + tick(iso[0], iso[2]) + tick(iso[1], iso[2]) +
    tri(equi) + tick(equi[0], equi[1], 3) + tick(equi[1], equi[2], 3) + tick(equi[2], equi[0], 3) +
    tri(rt) + right_mark(rt[0], 0, 90, 12) +
    text((80, 180), "متساوي الساقين", 13, INK, bold=True) + text((220, 180), "متقايس الأضلاع", 13, INK, bold=True) +
    text((370, 180), "قائم", 13, INK, bold=True))

# 7) الرباعيات الخاصة
rect = [(20, 40), (140, 40), (140, 120), (20, 120)]
lo = [(230, 20), (275, 80), (230, 140), (185, 80)]
sq = [(320, 40), (400, 40), (400, 120), (320, 120)]
def corners(ps):
    out = ""
    for i, p in enumerate(ps):
        q, r = ps[(i + 1) % 4], ps[i - 1]
        a1 = math.degrees(math.atan2(-(q[1] - p[1]), q[0] - p[0])); a2 = math.degrees(math.atan2(-(r[1] - p[1]), r[0] - p[0]))
        out += right_mark(p, a1, a2, 10)
    return out
figs["quadrilaterals"] = svg(430, 175, poly(rect, FILL) + corners(rect) + poly(lo, FILL) +
    "".join(tick(lo[i], lo[(i + 1) % 4]) for i in range(4)) + poly(sq, FILL) + corners(sq) +
    "".join(tick(sq[i], sq[(i + 1) % 4], 2) for i in range(4)) +
    text((80, 160), "مستطيل", 14, INK, bold=True) + text((230, 165), "معيّن", 14, INK, bold=True) + text((360, 160), "مربّع", 14, INK, bold=True))

# 8) الدائرة: المركز، نصف القطر، القطر، الوتر
C = (150, 110); R = 85
Bp, Cp = pt(*C, R, 200), pt(*C, R, 20); Ap = pt(*C, R, 95); D, E = pt(*C, R, 250), pt(*C, R, 320)
figs["circle"] = svg(420, 220, f'<circle cx="{C[0]}" cy="{C[1]}" r="{R}" fill="{FILL}" stroke="{INK}" stroke-width="2"/>' +
    line(Bp, Cp, BLUE, 2.2) + line(C, Ap, GOLD, 2.5) + line(D, E, RED, 2.2) +
    dot(C) + dot(Ap) + dot(Bp) + dot(Cp) + dot(D) + dot(E) +
    text((C[0] + 4, C[1] + 22), "O", bold=True) + text((Ap[0], Ap[1] - 10), "A", bold=True) +
    text((Bp[0] - 14, Bp[1] + 6), "B", bold=True) + text((Cp[0] + 14, Cp[1]), "C", bold=True) +
    text((D[0] - 8, D[1] + 18), "D", bold=True) + text((E[0] + 12, E[1] + 14), "E", bold=True) +
    text((340, 45), "[OA] نصف قطر", 13, "#9a6c00") + text((340, 70), "[BC] قطر", 13, BLUE) +
    text((340, 95), "[DE] وتر", 13, RED))

# 9) مساحة المثلث القائم = نصف مساحة المستطيل
figs["right_triangle_area"] = svg(320, 180, poly([(40, 30), (260, 30), (260, 140), (40, 140)], "none", INK, 1.6) +
    poly([(40, 30), (40, 140), (260, 140)], FILL, BLUE, 2.4) + line((40, 30), (260, 140), INK, 1.6, True) +
    right_mark((40, 140), 0, 90, 12) + text((150, 165), "a", 15, BLUE, bold=True) + text((22, 90), "b", 15, BLUE, bold=True) +
    text((112, 118), "(a × b) ÷ 2", 13, BLUE))

# 10) متوازي المستطيلات بالمنظور
fx, fy, w, h, dx, dy = 40, 70, 170, 100, 60, -40
F = [(fx, fy), (fx + w, fy), (fx + w, fy + h), (fx, fy + h)]
Bk = [(x + dx, y + dy) for x, y in F]
body = poly(F, FILL)
body += line(F[0], Bk[0]) + line(F[1], Bk[1]) + line(F[2], Bk[2])
body += line(Bk[0], Bk[1]) + line(Bk[1], Bk[2])
body += line(Bk[2], Bk[3], INK, 1.6, True) + line(Bk[3], Bk[0], INK, 1.6, True) + line(F[3], Bk[3], INK, 1.6, True)
body += text((fx + w / 2, fy + h + 22), "L (الطول)", 13, BLUE) + text((fx + w + dx / 2 + 26, fy + h + dy / 2 + 10), "l", 14, BLUE, bold=True)
body += text((fx - 14, fy + h / 2 + 5), "h", 14, BLUE, bold=True)
figs["cuboid"] = svg(320, 200, body)

# 11) تصميم (نشر) المكعب
s = 46; ox, oy = 30, 15
cells = [(1, 0), (0, 1), (1, 1), (2, 1), (3, 1), (1, 2)]
figs["cube_net"] = svg(220, 160, "".join(
    f'<rect x="{ox + c * s}" y="{oy + r * s}" width="{s}" height="{s}" fill="{FILL}" stroke="{INK}" stroke-width="2"/>' for c, r in cells))

# 12) مخطط بالأعمدة: الرياضة المفضّلة لتلاميذ قسم
data = [("كرة القدم", 12), ("السباحة", 8), ("كرة السلة", 6), ("الجري", 4)]
x0, y0, bw, gap, k = 50, 170, 50, 22, 11
b = line((x0, 15), (x0, y0)) + line((x0, y0), (350, y0))
for v in range(0, 14, 2):
    y = y0 - v * k; b += line((x0 - 5, y), (x0, y), INK, 1.5) + text((x0 - 10, y + 5), str(v), 12, INK, "end")
for i, (name, v) in enumerate(data):
    x = x0 + gap + i * (bw + gap)
    b += f'<rect x="{x}" y="{y0 - v * k}" width="{bw}" height="{v * k}" fill="{BLUE}" rx="3"/>'
    b += text((x + bw / 2, y0 + 18), name, 12) + text((x + bw / 2, y0 - v * k - 6), str(v), 12, BLUE, bold=True)
figs["bar_chart"] = svg(360, 200, b)

out = ["//! أشكال هندسية SVG — مولّدة آليًا بـ tools/figures.py (لا تعدّل هذا الملف يدويًا).", "",
       "pub fn figure(name: &str) -> Option<&'static str> {", "    Some(match name {"]
for k, v in figs.items():
    out.append(f'        "{k}" => r##"{v}"##,')
out += ["        _ => return None,", "    })", "}", "", "pub const NAMES: &[&str] = &[" + ", ".join(f'"{k}"' for k in figs) + "];", ""]
pathlib.Path(__file__).resolve().parent.parent.joinpath("src/figures.rs").write_text("\n".join(out), encoding="utf-8")
print("figures:", ", ".join(figs))
