"""Render documentation screenshots on Windows with Pillow installed.

Run from the repository root with: python tools/capture_docs.py
The eframe screenshot feature is used only for this documentation build.
Each run uses isolated preferences and disables automatic updates.
"""
import os
from pathlib import Path
import subprocess
import tempfile

from PIL import Image, ImageDraw, ImageFont

ROOT = Path(__file__).resolve().parents[1]
OUT = ROOT / "docs" / "media"
SHOTS = [
    ("diskcare-dark", "studio", "overview", "DiskCare · Тёмная"),
    ("diskcare-light", "light", "overview", "DiskCare · Светлая"),
    ("oled", "oled", "overview", "OLED Black"),
    ("overview", "win10", "overview", "Windows 10 · Обзор"),
    ("cleanup", "xp", "cleanup", "Windows XP · Очистка"),
    ("disks", "win98", "disks", "Windows 98 · Накопители"),
    ("drivers", "win7", "drivers", "Windows 7 · Драйверы"),
    ("settings", "vodka-orange", "settings", "VODKA Orange · Настройки"),
    ("gta", "gta6", "overview", "GTA 6 · Обзор"),
    ("vodka", "vodka-orange", "overview", "VODKA Orange · Обзор"),
]


def render():
    subprocess.run(["cargo", "build", "--release", "--locked", "--features",
                    "doc-capture"], cwd=ROOT, check=True)
    for name, theme, page, _ in SHOTS:
        with tempfile.TemporaryDirectory(prefix="diskcare-docs-") as temp:
            settings = Path(temp) / "DiskCare"
            settings.mkdir()
            (settings / "theme.txt").write_text(theme, encoding="utf-8")
            (settings / "settings.json").write_text(
                '{"auto_updates":false,"game_effects":false,"startup":"' + page + '"}',
                encoding="utf-8")
            env = dict(os.environ, LOCALAPPDATA=temp, EFRAME_SCREENSHOT_TO=str(OUT / f"{name}.png"))
            subprocess.run([str(ROOT / "target/release/diskcare.exe")], env=env, check=True, timeout=30)


def font(size, bold=False):
    name = "segoeuib.ttf" if bold else "segoeui.ttf"
    return ImageFont.truetype(str(Path(os.environ["WINDIR"]) / "Fonts" / name), size)


def presentation(name, title, size=(1280, 960)):
    w, h = size
    canvas = Image.new("RGB", size)
    draw = ImageDraw.Draw(canvas)
    for y in range(h):
        t = y / h
        draw.line((0, y, w, y), fill=(int(15 + 8*t), int(25 + 13*t), int(38 + 17*t)))
    draw.rounded_rectangle((36, 29, 42, 105), radius=3, fill="#45dfca")
    draw.text((58, 24), "DiskCare", font=font(43, True), fill="#f1f6ff")
    draw.text((60, 80), title, font=font(20), fill="#a8bfd1")
    draw.text((w-40, 43), "WINDOWS  /  RUST", font=font(15, True), fill="#55dfd0", anchor="ra")
    shot = Image.open(OUT / f"{name}.png").convert("RGB")
    shot.thumbnail((w-80, h-155), Image.Resampling.LANCZOS)
    x, y = (w-shot.width)//2, 128
    draw.rounded_rectangle((x-2, y-2, x+shot.width+2, y+shot.height+2), radius=10, fill="#395468")
    canvas.paste(shot, (x, y))
    return canvas


def compose():
    presentation("diskcare-dark", "Обслуживание системы · DiskCare").save(OUT / "hero.png", optimize=True)
    frames = []
    for name, _, _, title in SHOTS:
        frame = presentation(name, title, (960, 720))
        frames.append(frame.quantize(colors=192, method=Image.Quantize.MEDIANCUT))
    frames[0].save(OUT / "tour.gif", save_all=True, append_images=frames[1:],
                   duration=2200, loop=0, optimize=True, disposal=2)


if __name__ == "__main__":
    OUT.mkdir(parents=True, exist_ok=True)
    render()
    compose()
