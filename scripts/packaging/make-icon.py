"""Regenerate the Aquanter Surface app icons in assets/app-icon/.

Usage: python scripts/packaging/make-icon.py   (needs Pillow)
"""

from pathlib import Path

from PIL import Image, ImageDraw

OUT = Path(__file__).resolve().parents[2] / "assets" / "app-icon"
SS = 4  # supersampling factor
S = 1024 * SS
NAVY, TEAL = (10, 22, 38, 255), (60, 240, 210, 255)  # #0a1626, #3cf0d2


def px(v):
    return v * SS


def rows():
    """The Surface mark on a 256 grid: seven order-book rows tracing an S.

    Rows are 20 thick with 14 gaps; first/last centred, rows 2-6 shift in equal
    steps of 28, widths grow by 44 from the 44-wide middle row.
    """
    y0 = (256 - (7 * 20 + 6 * 14)) / 2
    for i, o in enumerate([0, -56, -28, 0, 28, 56, 0]):
        w = 44 + 44 * abs(i - 3)
        yield 128 + o - w / 2, y0 + i * 34, w, 20


def render():
    bg = Image.new("RGBA", (S, S))
    d = ImageDraw.Draw(bg)
    d.rounded_rectangle((px(40), px(40), px(984), px(984)), radius=px(230), fill=NAVY)
    # mark fills 66% of the 944 tile, centred
    k, off = 944 * 0.66 / 256, 40 + 944 * 0.17
    for x, y, w, h in rows():
        d.rounded_rectangle(
            (px(off + x * k), px(off + y * k), px(off + (x + w) * k), px(off + (y + h) * k)),
            radius=px(h * k / 2),
            fill=TEAL,
        )
    return bg.resize((1024, 1024), Image.LANCZOS)


def main():
    icon = render()
    (OUT / "linux").mkdir(parents=True, exist_ok=True)
    icon.save(OUT / "windows.png")
    icon.resize((512, 512), Image.LANCZOS).save(OUT / "linux" / "aquanter-surface.png")
    icon.save(
        OUT / "aquanter-surface.ico",
        sizes=[(16, 16), (24, 24), (32, 32), (48, 48), (64, 64), (128, 128), (256, 256)],
    )
    icon.save(OUT / "aquanter-surface.icns")
    (OUT / "windows-window.rgba").write_bytes(
        icon.resize((64, 64), Image.LANCZOS).convert("RGBA").tobytes()
    )


if __name__ == "__main__":
    main()
