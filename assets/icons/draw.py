"""Draw every icon of Ababuzubü from one mark: a chat bubble whose face is an "ü".

    python assets/icons/draw.py

Needs Pillow and Playwright's Chromium. Writes the files beside this script; the
bubble and the face are also in src/ui/peer_qr/qr_path.rs.
"""
import io
import math
import pathlib

from PIL import Image
from playwright.sync_api import sync_playwright

HERE = pathlib.Path(__file__).parent
BUBBLE = ('M512 196C296 196 150 326 150 500c0 98 46 182 122 238 6 62-20 112-62 150-10 9-3 24 11 23'
          ' 92-6 168-40 222-84 22 3 45 5 69 5 216 0 362-132 362-332S728 196 512 196Z')
# Top left, middle and bottom right of the background; its glow; the shadow.
COLORS = {
    'classic': ('#ffa14f', '#f8436f', '#8f2fe0', '#ffe3a3', '#5a0a5c'),
    'sunset': ('#ffc247', '#fb6a3c', '#d4234f', '#fff0b0', '#6b1408'),
    'mint': ('#7df0b4', '#17b890', '#0a6f8f', '#e6ffd6', '#03343f'),
    'violet': ('#b79bff', '#7c4dff', '#3a1fb8', '#f0dcff', '#160a55'),
    'midnight': ('#3a3170', '#1d1642', '#0b0820', '#6a5cc0', '#000000'),
}


def squircle(radius):
    points = []
    for step in range(720):
        angle = step * math.pi / 360
        x, y = (math.copysign(abs(v) ** 0.4, v) for v in (math.cos(angle), math.sin(angle)))
        points.append(f'{512 + radius * x:.1f} {512 + radius * y:.1f}')
    return 'M' + 'L'.join(points) + 'Z'


def face(paint, small):
    # At taskbar sizes the face is larger and heavier, or it closes up.
    eye, dx, line, half = (72, 116, 118, 156) if small else (59, 108, 98, 144)
    return (f'<circle cx="{512 - dx}" cy="402" r="{eye}" fill="{paint}"/>'
            f'<circle cx="{512 + dx}" cy="402" r="{eye}" fill="{paint}"/>'
            f'<path d="M{512 - half} 546v10a{half} {half} 0 0 0 {2 * half} 0v-10" fill="none"'
            f' stroke="{paint}" stroke-width="{line}" stroke-linecap="round"/>')


def app_icon(name, small=False, full_bleed=False):
    a, b, c, glow, shade = COLORS[name]
    dark = name == 'midnight'
    # The night icon keeps the classic colors in its face.
    ink = COLORS['classic'][:3] if dark else (a, b, c)
    if name == 'mint':
        ink = ('#22c79a', '#0fa08a', '#0a6f8f')
    shape = 'M0 0H1024V1024H0Z' if full_bleed else squircle(500 if small else 488)
    scale, top = (1.13, 540) if small else (0.97, 532)
    shadow = '' if small else 'filter="url(#shadow)"'
    rim = '' if small or full_bleed else (
        f'<path d="{shape}" fill="none" stroke="url(#rim)" stroke-width="8" clip-path="url(#shape)"/>')
    return f'''<svg xmlns="http://www.w3.org/2000/svg" viewBox="0 0 1024 1024"><defs>
<clipPath id="shape"><path d="{shape}"/></clipPath>
<linearGradient id="back" x1=".1" y1="0" x2=".85" y2="1"><stop offset="0" stop-color="{a}"/><stop offset=".48" stop-color="{b}"/><stop offset="1" stop-color="{c}"/></linearGradient>
<radialGradient id="glow" cx=".25" cy=".06" r=".8"><stop offset="0" stop-color="{glow}" stop-opacity=".7"/><stop offset="1" stop-color="{glow}" stop-opacity="0"/></radialGradient>
<linearGradient id="rim" x1="0" y1="0" x2="0" y2="1"><stop offset="0" stop-color="#fff" stop-opacity=".55"/><stop offset=".35" stop-color="#fff" stop-opacity=".05"/><stop offset="1" stop-color="#fff" stop-opacity="0"/></linearGradient>
<linearGradient id="paper" x1="0" y1="0" x2="0" y2="1"><stop offset=".35" stop-color="#fff"/><stop offset="1" stop-color="#f6e8f6"/></linearGradient>
<linearGradient id="ink" x1="300" y1="330" x2="720" y2="760" gradientUnits="userSpaceOnUse"><stop offset="0" stop-color="{ink[0]}"/><stop offset=".45" stop-color="{ink[1]}"/><stop offset="1" stop-color="{ink[2]}"/></linearGradient>
<filter id="shadow" x="-30%" y="-30%" width="160%" height="170%"><feDropShadow dx="0" dy="24" stdDeviation="26" flood-color="{shade}" flood-opacity=".4"/></filter></defs>
<g clip-path="url(#shape)"><path d="{shape}" fill="url(#back)"/><path d="{shape}" fill="url(#glow)"/>
<g transform="translate(512 512) scale({scale}) translate(-512 -{top})"><path d="{BUBBLE}" fill="url(#paper)" {shadow}/>{face('url(#ink)', small)}</g></g>{rim}</svg>'''


def template():
    return (f'<svg xmlns="http://www.w3.org/2000/svg" viewBox="132 160 760 760" width="512" height="512">'
            f'<path fill="#000" d="{BUBBLE}"/>{face("#fff", True)}</svg>\n')


def main():
    with sync_playwright() as playwright:
        browser = playwright.chromium.launch()
        page = browser.new_page()

        def render(svg, size):
            page.set_viewport_size({'width': 1024, 'height': 1024})
            page.set_content('<style>*{margin:0}svg{display:block;width:1024px;height:1024px}</style>' + svg)
            image = Image.open(io.BytesIO(page.screenshot(omit_background=True))).convert('RGBA')
            return image if size == 1024 else image.resize((size, size), Image.LANCZOS)

        def icon(size, name='classic'):
            return render(app_icon(name, small=size <= 32), size)

        (HERE / 'app-icon.svg').write_text(app_icon('classic') + '\n')
        for folder in (HERE / 'hicolor').iterdir():
            icon(int(folder.name.split('x')[0])).save(folder / 'apps' / 'quill.png')
        sizes = [16, 20, 24, 32, 40, 48, 64, 96, 128, 256]
        images = [icon(size) for size in sizes]
        images[-1].save(HERE / 'Quill.ico', sizes=[(s, s) for s in sizes], append_images=images[:-1])
        render(app_icon('classic', full_bleed=True), 1024).save(HERE / 'quill-1024-fullbleed.png')
        # The tray shows this at 16 to 32 px.
        (HERE / 'tray-64.rgba').write_bytes(render(app_icon('classic', small=True), 64).tobytes())
        for name in ('midnight', 'sunset', 'mint', 'violet'):
            icon(256, name).save(HERE / 'app' / f'{name}.png')
        (HERE / 'tray-template.svg').write_text(template())
        # Alpha of the mask: the bubble is black, the face is cut out of it.
        shape = render(template(), 64)
        mask = bytes(alpha * (255 - red) // 255 for red, _, _, alpha in shape.getdata())
        (HERE / 'tray-template-64.a8').write_bytes(mask)
        browser.close()


if __name__ == '__main__':
    main()
