"""Genera los íconos de RustyPics: cámara de contorno + obturador [ O ].

- app_flat.png : versión plana, ladrillo de arcilla vibrante (barra de título / egui)
- app_rust.png : versión con efecto óxido (escritorio)
- icon.ico     : .ico multi-tamaño desde la versión óxido
"""
import math
import random
from PIL import Image, ImageDraw, ImageFilter

random.seed(7)

S = 512  # lienzo de trabajo (se escala con antialiasing)
FLAT = (204, 74, 44, 255)      # ladrillo de arcilla vibrante #CC4A2C
RUST_BASE = (183, 65, 14)      # óxido clásico #B7410E
RUST_DARK = (97, 33, 8)
RUST_LIGHT = (224, 122, 63)


def camera_draw(size, color, lw):
    """Contorno de cámara + circunferencia de obturador, estilo [ O ]."""
    img = Image.new("RGBA", (size, size), (0, 0, 0, 0))
    d = ImageDraw.Draw(img)
    u = size / 512.0

    def rect(x0, y0, x1, y1, r):
        return [x0 * u, y0 * u, x1 * u, y1 * u], r * u

    # cuerpo de la cámara (rectángulo redondeado, solo contorno)
    (bx0, by0, bx1, by1), br = rect(80, 168, 432, 400, 44)
    d.rounded_rectangle([bx0, by0, bx1, by1], radius=br, outline=color, width=int(lw * u))

    # visor / prismática superior (contorno)
    (vx0, vy0, vx1, vy1), vr = rect(200, 120, 312, 176, 16)
    d.rounded_rectangle([vx0, vy0, vx1, vy1], radius=vr, outline=color, width=int(lw * u))

    # obturador: círculo exterior + anillo interior (el [ O ])
    cx, cy, r = 256 * u, 284 * u, 84 * u
    w = int(lw * u)
    d.ellipse([cx - r, cy - r, cx + r, cy + r], outline=color, width=w)
    r2 = 40 * u
    d.ellipse([cx - r2, cy - r2, cx + r2, cy + r2], outline=color, width=int(w * 0.7))

    # punto de flash (detalle)
    fx, fy, fr = 388 * u, 208 * u, 13 * u
    d.ellipse([fx - fr, fy - fr, fx + fr, fy + fr], fill=color)
    return img


def rustify(img):
    """Superficie de óxido: base + manchas oscuras + motas brillantes."""
    base = Image.new("RGBA", img.size, RUST_BASE + (255,))
    # manchas grandes oscuras
    blotch = Image.new("RGBA", img.size, (0, 0, 0, 0))
    bd = ImageDraw.Draw(blotch)
    for _ in range(40):
        x = random.randint(0, img.width)
        y = random.randint(0, img.height)
        r = random.randint(20, 70)
        a = random.randint(40, 110)
        bd.ellipse([x - r, y - r, x + r, y + r], fill=RUST_DARK + (a,))
    blotch = blotch.filter(ImageFilter.GaussianBlur(14))
    base = Image.alpha_composite(base, blotch)
    # motas más oscuras y brillantes (grano de óxido)
    px = base.load()
    for _ in range(9000):
        x = random.randint(0, img.width - 1)
        y = random.randint(0, img.height - 1)
        t = random.random()
        c = RUST_DARK if t < 0.45 else (RUST_LIGHT if t < 0.7 else RUST_BASE)
        px[x, y] = c + (random.randint(60, 160),)
    base = base.filter(ImageFilter.GaussianBlur(0.6))
    # recortar con el alfa de la cámara y oscurecer levemente el contorno
    out = Image.new("RGBA", img.size, (0, 0, 0, 0))
    out.paste(base, (0, 0), img)
    # sombra interna sutil bajo el contorno
    shadow = Image.new("RGBA", img.size, (0, 0, 0, 0))
    sd = ImageDraw.Draw(shadow)
    # realzar el trazo: copiar el alfa de la cámara como brillo cálido
    glow = Image.new("RGBA", img.size, RUST_LIGHT + (0,))
    glow.putalpha(img.split()[3].point(lambda a: a // 3))
    out = Image.alpha_composite(out, glow)
    return out


def main():
    # --- plana (barra de título) ---
    flat = camera_draw(S, FLAT, 30)
    flat_small = flat.resize((64, 64), Image.LANCZOS)
    flat_small.save("assets/icons/app_flat.png")
    flat.resize((256, 256), Image.LANCZOS).save("assets/icons/app_flat_256.png")

    # --- óxido (escritorio) ---
    line = camera_draw(S, (255, 255, 255, 255), 30)  # máscara
    rusty = rustify(line)
    rusty.resize((256, 256), Image.LANCZOS).save("assets/icons/app_rust_256.png")

    # --- .ico multi-tamaño (escrito a mano: Pillow solo incrusta 16px) ---
    sizes = [16, 24, 32, 48, 64, 128, 256]
    import struct
    import io as _io

    entries = []
    blobs = []
    offset = 6 + 16 * len(sizes)  # ICONDIR + directorio
    for s in sizes:
        small = rusty.resize((s, s), Image.LANCZOS)
        buf = _io.BytesIO()
        # PNG directo: Windows acepta PNG embebido en el .ico desde Vista
        small.save(buf, format="PNG")
        data = buf.getvalue()
        w = 0 if s >= 256 else s
        entries.append(struct.pack("<BBBBHHII", w, w, 0, 0, 1, 32, len(data), offset))
        blobs.append(data)
        offset += len(data)
    header = struct.pack("<HHH", 0, 1, len(sizes))
    with open("assets/icon.ico", "wb") as f:
        f.write(header)
        for e in entries:
            f.write(e)
        for b in blobs:
            f.write(b)
    print("ok: app_flat.png, app_flat_256.png, app_rust_256.png, icon.ico")


if __name__ == "__main__":
    main()