#!/usr/bin/env python3
"""Gera logo.svg, print.png e demo.gif (PIL). grafico.svg vem do proprio agente."""
import math, os
from PIL import Image, ImageDraw, ImageFont

ROOT = os.path.dirname(os.path.dirname(os.path.abspath(__file__)))
NUM = "1087"; TITLE = "Public Lighting Atlas"; ACC = (56, 225, 255); ACC2 = (124, 92, 255)
HERO = "mapa"; BARS = [('Centro', 97.2), ('Jardim Aurora', 92.1), ('Vila Esperança', 81.4), ('Parque Industrial', 97.4), ('Alto da Serra', 90.2), ('Ribeirão', 78.1)]  # (rotulo, valor 0-100)

def font(sz, bold=True):
    name = "DejaVuSans-Bold.ttf" if bold else "DejaVuSans.ttf"
    try:
        return ImageFont.truetype("/usr/share/fonts/truetype/dejavu/" + name, sz)
    except Exception:
        return ImageFont.load_default()

def bg(w, h):
    img = Image.new("RGB", (w, h), (7, 11, 22))
    d = ImageDraw.Draw(img, "RGBA")
    for i in range(60):
        r = 420 - i * 7
        d.ellipse([w - r, -r // 2, w + r, r], fill=ACC + (5,))
        d.ellipse([-r, h - r, r, h + r // 2], fill=ACC2 + (4,))
    return img

def card(d, box, fill=(255, 255, 255, 14), outline=(255, 255, 255, 34), rad=22):
    d.rounded_rectangle(box, radius=rad, fill=fill, outline=outline, width=1)

def draw_hero(d, x, y, w, h, phase):
    if HERO == "mapa":
        cols, rows = 3, 2
        cw, ch = (w - 24) / cols, (h - 12) / rows
        for i, (label, v) in enumerate(BARS):
            cx, cy = x + (i % cols) * (cw + 12), y + (i // cols) * (ch + 12)
            glow = ACC if v >= 95 else ((255, 179, 92) if v >= 85 else (255, 107, 107))
            card(d, [cx, cy, cx + cw, cy + ch], outline=glow + (160,) if i == phase % 6 else (255, 255, 255, 34))
            d.text((cx + 16, cy + 12), label.upper(), font=font(15), fill=(154, 167, 199))
            d.text((cx + 16, cy + 34), "%.1f%%" % v, font=font(38), fill=glow)
            lit = round(18 * v / 100)
            for j in range(18):
                px, py = cx + 16 + (j % 9) * 20, cy + ch - 42 + (j // 9) * 20
                d.ellipse([px, py, px + 10, py + 10], fill=glow if j < lit else (42, 51, 80))
    elif HERO == "matriz":
        rh = (h - 10) / max(1, len(BARS))
        for i, (label, v) in enumerate(BARS):
            cy = y + i * (rh + 8)
            glow = (255, 71, 87) if v >= 70 else ((255, 107, 107) if v >= 45 else ((255, 179, 92) if v >= 25 else (61, 220, 132)))
            card(d, [x, cy, x + w, cy + rh], outline=glow + (170,) if i == phase % len(BARS) else (255, 255, 255, 30), rad=14)
            d.text((x + 16, cy + rh / 2 - 11), label[:26], font=font(17), fill=(238, 242, 255))
            bx = x + w * 0.42; bw = w * 0.42
            d.rounded_rectangle([bx, cy + rh / 2 - 9, bx + bw, cy + rh / 2 + 9], radius=9, fill=(255, 255, 255, 22))
            d.rounded_rectangle([bx, cy + rh / 2 - 9, bx + bw * v / 100, cy + rh / 2 + 9], radius=9, fill=glow)
            d.text((x + w - 70, cy + rh / 2 - 16), "%d" % v, font=font(30), fill=glow)
    elif HERO == "sliders":
        labels = ["Poles 1200", "Dimming 30%", "Hours 11.5", "Tariff 0.85"]
        fracs = [0.22, 0.38, 0.69, 0.36]
        for i, (label, fr) in enumerate(zip(labels, fracs)):
            cy = y + 20 + i * (h / 4)
            wob = 0.06 * math.sin(phase / 2.2 + i)
            d.text((x, cy - 26), label, font=font(19), fill=(154, 167, 199))
            d.rounded_rectangle([x, cy, x + w, cy + 12], radius=6, fill=(255, 255, 255, 26))
            d.rounded_rectangle([x, cy, x + w * (fr + wob), cy + 12], radius=6, fill=ACC)
            kx = x + w * (fr + wob)
            d.ellipse([kx - 15, cy - 9, kx + 15, cy + 21], fill=(238, 242, 255), outline=ACC, width=4)
    else:  # paineis
        cols, rows = 3, 2
        cw, ch = (w - 24) / cols, (h - 12) / rows
        for i, (label, v) in enumerate(BARS):
            cx, cy = x + (i % cols) * (cw + 12), y + (i // cols) * (ch + 12)
            glow = (61, 220, 132) if v >= 80 else ((255, 179, 92) if v >= 65 else (255, 107, 107))
            card(d, [cx, cy, cx + cw, cy + ch], outline=glow + (160,) if i == phase % 6 else (255, 255, 255, 34))
            d.line([cx + 14, cy + 4, cx + cw - 14, cy + 4], fill=glow, width=4)
            d.text((cx + 16, cy + 16), label, font=font(18), fill=(238, 242, 255))
            d.text((cx + 16, cy + 42), "%d" % v, font=font(40), fill=glow)
            for j, fr in enumerate([v / 100, max(0.1, v / 100 - 0.18), 0.35]):
                by = cy + ch - 66 + j * 20
                d.rounded_rectangle([cx + 16, by, cx + cw - 16, by + 9], radius=5, fill=(255, 255, 255, 24))
                d.rounded_rectangle([cx + 16, by, cx + 16 + (cw - 32) * fr, by + 9], radius=5, fill=glow)

def frame(w, h, phase):
    img = bg(w, h); d = ImageDraw.Draw(img, "RGBA")
    s = w / 1200.0
    d.rounded_rectangle([48*s, 42*s, 118*s, 112*s], radius=int(18*s), fill=ACC)
    d.text((83*s, 77*s), NUM, font=font(int(24*s)), fill=(10, 15, 30), anchor="mm")
    d.text((140*s, 46*s), TITLE, font=font(int(36*s)), fill=(238, 242, 255))
    d.text((140*s, 92*s), "ARA " + NUM + " · EN / PT / ES · 127.0.0.1", font=font(int(19*s), False), fill=(154, 167, 199))
    for i, lang in enumerate(["EN", "PT", "ES"]):
        bx = w - 270*s + i * 78*s
        on = (phase // 4) % 3 == i
        d.rounded_rectangle([bx, 48*s, bx + 66*s, 92*s], radius=int(22*s),
                            fill=ACC + (255,) if on else (255, 255, 255, 16))
        d.text((bx + 33*s, 70*s), lang, font=font(int(19*s)),
               fill=(10, 15, 30) if on else (154, 167, 199), anchor="mm")
    draw_hero(d, 48*s, 150*s, w - 96*s, h - 210*s, phase)
    return img

def main():
    assets = os.path.join(ROOT, "assets"); os.makedirs(assets, exist_ok=True)
    acc = "#%02x%02x%02x" % ACC; acc2 = "#%02x%02x%02x" % ACC2
    logo = ('<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 120 120">'
            '<defs><linearGradient id="g" x1="0" y1="0" x2="1" y2="1">'
            '<stop offset="0" stop-color="%s"/><stop offset="1" stop-color="%s"/></linearGradient></defs>'
            '<rect width="120" height="120" rx="28" fill="#070b16"/>'
            '<rect x="10" y="10" width="100" height="100" rx="24" fill="url(#g)" opacity="0.18"/>'
            '<circle cx="38" cy="42" r="10" fill="%s"/><circle cx="82" cy="42" r="10" fill="%s" opacity="0.75"/>'
            '<circle cx="60" cy="78" r="12" fill="%s"/>'
            '<text x="60" y="104" text-anchor="middle" font-family="sans-serif" font-size="17" '
            'font-weight="bold" fill="#eef2ff">%s</text></svg>\n') % (acc, acc2, acc, acc, acc2, NUM)
    open(os.path.join(assets, "logo.svg"), "w").write(logo)
    frame(1200, 760, 0).save(os.path.join(assets, "print.png"))
    frames = [frame(900, 570, i) for i in range(12)]
    frames[0].save(os.path.join(assets, "demo.gif"), save_all=True,
                   append_images=frames[1:], duration=420, loop=0)
    print("assets ok: logo.svg print.png demo.gif")

if __name__ == "__main__":
    main()
