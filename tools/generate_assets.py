#!/usr/bin/env python3
"""
Lanternbound — Kestrel-48 Pixel Art, Normal Map & Emissive Asset Compiler.
"""
import math
import os
from PIL import Image
import numpy as np

OUT_DIR = os.path.join(os.path.dirname(os.path.dirname(os.path.abspath(__file__))), "assets")
os.makedirs(OUT_DIR, exist_ok=True)

PAL = {
    ".": (0, 0, 0, 0),
    "K": (20, 18, 29, 255),
    "D": (38, 34, 52, 255),
    "S": (68, 66, 86, 255),
    "L": (118, 120, 138, 255),
    "W": (236, 234, 224, 255),
    "g0": (24, 48, 38, 255),
    "g1": (39, 78, 54, 255),
    "g2": (63, 118, 68, 255),
    "g3": (104, 158, 78, 255),
    "g4": (158, 206, 102, 255),
    "b0": (48, 29, 24, 255),
    "b1": (84, 52, 36, 255),
    "b2": (126, 82, 52, 255),
    "b3": (168, 118, 74, 255),
    "b4": (212, 168, 106, 255),
    "e0": (96, 28, 28, 255),
    "e1": (166, 48, 38, 255),
    "e2": (224, 96, 46, 255),
    "e3": (248, 168, 58, 255),
    "e4": (255, 232, 134, 255),
    "t0": (18, 42, 68, 255),
    "t1": (28, 76, 112, 255),
    "t2": (48, 126, 158, 255),
    "t3": (96, 186, 204, 255),
    "t4": (186, 238, 244, 255),
    "v0": (34, 22, 56, 255),
    "v1": (66, 42, 104, 255),
    "v2": (118, 76, 166, 255),
    "v3": (186, 138, 232, 255),
    "sk0": (184, 128, 96, 255),
    "sk1": (228, 178, 140, 255),
    "sk2": (248, 212, 178, 255),
    "c0": (26, 62, 74, 255),
    "c1": (42, 102, 112, 255),
    "c2": (78, 148, 152, 255),
    "r0": (118, 34, 48, 255),
    "r1": (176, 52, 68, 255),
    "r2": (224, 92, 96, 255),
}

def generate_normal_and_emissive(albedo, emissive_mask=None):
    arr = np.array(albedo, dtype=np.float32)
    h, w, _ = arr.shape
    alpha = arr[:, :, 3] / 255.0
    lum = (0.299 * arr[:, :, 0] + 0.587 * arr[:, :, 1] + 0.114 * arr[:, :, 2]) / 255.0
    height = lum * 0.75 + alpha * 0.25
    padded = np.pad(height, 1, mode="edge")
    dx = (padded[1:-1, 2:] - padded[1:-1, :-2]) * 1.8
    dy = (padded[2:, 1:-1] - padded[:-2, 1:-1]) * 1.8
    nx, ny, nz = -dx, dy, np.ones_like(dx) * 0.85
    norm = np.sqrt(nx * nx + ny * ny + nz * nz) + 1e-6
    nx, ny, nz = nx / norm, ny / norm, nz / norm
    normal_rgb = np.zeros((h, w, 4), dtype=np.uint8)
    normal_rgb[:, :, 0] = np.clip((nx * 0.5 + 0.5) * 255.0, 0, 255).astype(np.uint8)
    normal_rgb[:, :, 1] = np.clip((ny * 0.5 + 0.5) * 255.0, 0, 255).astype(np.uint8)
    normal_rgb[:, :, 2] = np.clip((nz * 0.5 + 0.5) * 255.0, 0, 255).astype(np.uint8)
    normal_rgb[:, :, 3] = (alpha * 255.0).astype(np.uint8)
    if emissive_mask is None:
        emissive_mask = Image.new("RGBA", (w, h), (0, 0, 0, 0))
    return Image.fromarray(normal_rgb, "RGBA"), emissive_mask

def put_px(img, emi, x, y, key, glow=False):
    if 0 <= x < img.width and 0 <= y < img.height:
        col = PAL[key]
        if col[3] > 0:
            img.putpixel((x, y), col)
            if glow or key in ("e4",):
                emi.putpixel((x, y), col)

def draw_rect_px(img, emi, x0, y0, w, h, key, glow=False):
    for yy in range(y0, y0 + h):
        for xx in range(x0, x0 + w):
            put_px(img, emi, xx, yy, key, glow)

def draw_ellipse_px(img, emi, cx, cy, rx, ry, key, glow=False):
    for yy in range(int(cy - ry - 1), int(cy + ry + 2)):
        for xx in range(int(cx - rx - 1), int(cx + rx + 2)):
            if ((xx - cx) / max(rx, 0.5)) ** 2 + ((yy - cy) / max(ry, 0.5)) ** 2 <= 1.0:
                put_px(img, emi, xx, yy, key, glow)

def add_outline(img, outline_col=PAL["K"]):
    src = img.copy()
    w, h = src.size
    px = src.load()
    out = img.load()
    for y in range(h):
        for x in range(w):
            if px[x, y][3] == 0:
                for dx, dy in ((-1, 0), (1, 0), (0, -1), (0, 1)):
                    nx, ny = x + dx, y + dy
                    if 0 <= nx < w and 0 <= ny < h and px[nx, ny][3] > 0:
                        out[x, y] = outline_col
                        break

def build_tileset():
    img = Image.new("RGBA", (128, 96), (0, 0, 0, 0))
    emi = Image.new("RGBA", (128, 96), (0, 0, 0, 0))
    tile_xy = lambda idx: ((idx % 8) * 16, (idx // 8) * 16)

    for variant in range(4):
        ox, oy = tile_xy(variant)
        draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
        for y in range(16):
            for x in range(16):
                hsh = (x * 37 + y * 91 + variant * 53) % 19
                if hsh in (0, 7): put_px(img, emi, ox + x, oy + y, "g1")
                elif hsh == 3: put_px(img, emi, ox + x, oy + y, "g3")
        tufts = [(3, 4), (11, 10), (6, 13)] if variant != 3 else [(2, 12), (12, 5)]
        for tx, ty in tufts:
            put_px(img, emi, ox + tx, oy + ty, "g1")
            put_px(img, emi, ox + tx, oy + ty - 1, "g3")
            if variant == 1: put_px(img, emi, ox + tx + 1, oy + ty - 1, "g4")
        if variant == 3:
            for fx, fy, fc in [(4, 5, "e3"), (11, 4, "t3"), (8, 11, "e4"), (13, 12, "e3")]:
                put_px(img, emi, ox + fx, oy + fy, fc, glow=(fc == "e4"))
                put_px(img, emi, ox + fx, oy + fy + 1, "g1")

    for v, idx in enumerate((4, 5)):
        ox, oy = tile_xy(idx)
        draw_rect_px(img, emi, ox, oy, 16, 16, "D")
        for sx, sy, sw, sh in [(1,1,6,4),(8,1,7,4),(0,6,4,4),(5,6,6,4),(12,6,4,4),(1,11,7,4),(9,11,6,4)]:
            draw_rect_px(img, emi, ox + sx, oy + sy, sw, sh, "S")
            draw_rect_px(img, emi, ox + sx, oy + sy, sw - 1, 1, "L")
            draw_rect_px(img, emi, ox + sx, oy + sy + sh - 1, sw, 1, "D")
        if v == 1:
            for mx, my in [(0,5),(7,5),(8,10),(1,15),(14,10)]:
                put_px(img, emi, ox + mx, oy + my, "g2")
                put_px(img, emi, ox + mx + 1, oy + my, "g3")

    ox, oy = tile_xy(6)
    draw_rect_px(img, emi, ox, oy, 16, 16, "b0")
    for py in (1, 5, 9, 13):
        draw_rect_px(img, emi, ox, oy + py, 16, 3, "b2")
        draw_rect_px(img, emi, ox, oy + py, 16, 1, "b3")
        put_px(img, emi, ox + 2, oy + py + 1, "b0")
        put_px(img, emi, ox + 13, oy + py + 1, "b0")

    ox, oy = tile_xy(7)
    draw_rect_px(img, emi, ox, oy, 16, 16, "b1")
    for y in range(16):
        for x in range(16):
            if (x * 13 + y * 29) % 11 == 0: put_px(img, emi, ox + x, oy + y, "b0")
            elif (x * 17 + y * 7) % 13 == 0: put_px(img, emi, ox + x, oy + y, "b2")

    for f in range(4):
        ox, oy = tile_xy(8 + f)
        draw_rect_px(img, emi, ox, oy, 16, 16, "t1")
        for y in range(16):
            for x in range(16):
                wave = (x + f * 4 + (y // 4) * 3) % 16
                if y % 4 == 1 and wave in (2, 3, 4): put_px(img, emi, ox + x, oy + y, "t2")
                if y % 8 == 2 and wave == 3: put_px(img, emi, ox + x, oy + y, "t3")
                if y % 8 == 6 and wave == 10: put_px(img, emi, ox + x, oy + y, "t4")
                if y % 4 == 3 and wave in (7, 8): put_px(img, emi, ox + x, oy + y, "t0")

    for f, idx in enumerate((12, 13)):
        ox, oy = tile_xy(idx)
        draw_rect_px(img, emi, ox, oy, 16, 16, "g1")
        for bx in (2, 5, 9, 13):
            for by in range(3, 15):
                sx = bx + (f if by < 8 else 0)
                col = "g3" if by < 6 else ("g2" if by < 11 else "g0")
                put_px(img, emi, ox + min(15, sx), oy + by, col)
                if by == 4 and bx in (5, 13):
                    put_px(img, emi, ox + min(15, sx), oy + by - 1, "b3")
                    put_px(img, emi, ox + min(15, sx), oy + by, "b2")
        put_px(img, emi, ox + 7 + f, oy + 5, "e4", glow=True)

    ox, oy = tile_xy(14)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_ellipse_px(img, emi, ox + 8, oy + 8, 6, 5, "S")
    draw_ellipse_px(img, emi, ox + 8, oy + 7, 5, 4, "L")
    for rx, ry in [(8,5),(8,6),(8,7),(8,8),(8,9),(6,7),(10,7),(7,6),(9,6)]:
        put_px(img, emi, ox + rx, oy + ry, "v3", glow=True)

    ox, oy = tile_xy(15)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_rect_px(img, emi, ox + 4, oy + 3, 8, 11, "S")
    draw_rect_px(img, emi, ox + 5, oy + 2, 6, 1, "L")
    draw_rect_px(img, emi, ox + 5, oy + 4, 6, 8, "L")
    draw_rect_px(img, emi, ox + 6, oy + 6, 4, 1, "D")
    draw_rect_px(img, emi, ox + 6, oy + 8, 4, 1, "D")

    for i in (16, 17, 18, 19):
        ux, uy = tile_xy(i)
        draw_rect_px(img, emi, ux, uy, 16, 16, "g2")
    tree_tmp = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    tree_emi = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    draw_rect_px(tree_tmp, tree_emi, 12, 18, 8, 12, "b1")
    draw_rect_px(tree_tmp, tree_emi, 14, 18, 3, 12, "b2")
    draw_rect_px(tree_tmp, tree_emi, 10, 27, 12, 3, "b0")
    draw_ellipse_px(tree_tmp, tree_emi, 16, 13, 13, 10, "g0")
    draw_ellipse_px(tree_tmp, tree_emi, 15, 11, 12, 9, "g1")
    draw_ellipse_px(tree_tmp, tree_emi, 12, 10, 7, 6, "g2")
    draw_ellipse_px(tree_tmp, tree_emi, 20, 11, 7, 6, "g2")
    draw_ellipse_px(tree_tmp, tree_emi, 15, 7, 8, 5, "g3")
    draw_ellipse_px(tree_tmp, tree_emi, 13, 5, 4, 2, "g4")
    add_outline(tree_tmp)
    for tid, qx, qy in [(16, 0, 0), (17, 16, 0), (18, 0, 16), (19, 16, 16)]:
        ux, uy = tile_xy(tid)
        img.alpha_composite(tree_tmp.crop((qx, qy, qx + 16, qy + 16)), (ux, uy))

    for side, idx in enumerate((20, 21)):
        ox, oy = tile_xy(idx)
        draw_rect_px(img, emi, ox, oy, 16, 16, "b1")
        for row in range(0, 16, 4):
            draw_rect_px(img, emi, ox, oy + row, 16, 3, "b3" if row < 8 else "b2")
            draw_rect_px(img, emi, ox, oy + row, 16, 1, "b4" if row < 6 else "b3")
        draw_rect_px(img, emi, ox + (0 if side == 0 else 14), oy, 2, 16, "b0")

    ox, oy = tile_xy(22)
    draw_rect_px(img, emi, ox, oy, 16, 16, "W")
    draw_rect_px(img, emi, ox, oy, 16, 2, "b1")
    draw_rect_px(img, emi, ox, oy + 14, 16, 2, "S")
    draw_rect_px(img, emi, ox, oy, 2, 16, "b1")
    draw_rect_px(img, emi, ox + 14, oy, 2, 16, "b1")

    ox, oy = tile_xy(23)
    draw_rect_px(img, emi, ox, oy, 16, 16, "W")
    draw_rect_px(img, emi, ox, oy, 16, 2, "b1")
    draw_rect_px(img, emi, ox, oy + 14, 16, 2, "S")
    draw_rect_px(img, emi, ox + 3, oy + 4, 10, 8, "b0")
    draw_rect_px(img, emi, ox + 4, oy + 5, 8, 6, "e3", glow=True)
    draw_rect_px(img, emi, ox + 5, oy + 6, 6, 4, "e4", glow=True)
    draw_rect_px(img, emi, ox + 7, oy + 4, 2, 8, "b0")
    draw_rect_px(img, emi, ox + 3, oy + 7, 10, 2, "b0")

    ox, oy = tile_xy(24)
    draw_rect_px(img, emi, ox, oy, 16, 16, "W")
    draw_rect_px(img, emi, ox + 3, oy + 2, 10, 14, "b0")
    draw_rect_px(img, emi, ox + 4, oy + 3, 8, 13, "b2")
    draw_rect_px(img, emi, ox + 5, oy + 4, 6, 11, "b1")
    put_px(img, emi, ox + 10, oy + 9, "e3", glow=True)

    ox, oy = tile_xy(25)
    draw_rect_px(img, emi, ox, oy, 16, 16, "D")
    for sy in (1, 6, 11):
        draw_rect_px(img, emi, ox + 1, oy + sy, 6, 4, "S")
        draw_rect_px(img, emi, ox + 8, oy + sy, 7, 4, "S")
        draw_rect_px(img, emi, ox + 1, oy + sy, 6, 1, "L")
        draw_rect_px(img, emi, ox + 8, oy + sy, 7, 1, "L")

    ox, oy = tile_xy(26)
    draw_rect_px(img, emi, ox, oy, 16, 16, "D")
    draw_ellipse_px(img, emi, ox + 8, oy + 10, 6, 6, "e1", glow=True)
    draw_ellipse_px(img, emi, ox + 8, oy + 11, 4, 4, "e2", glow=True)
    draw_ellipse_px(img, emi, ox + 8, oy + 12, 2, 2, "e4", glow=True)

    ox, oy = tile_xy(27)
    draw_rect_px(img, emi, ox, oy, 16, 16, "D")
    draw_rect_px(img, emi, ox + 1, oy + 1, 14, 2, "b1")
    draw_ellipse_px(img, emi, ox + 8, oy + 9, 5, 5, "b3")
    draw_rect_px(img, emi, ox + 3, oy + 11, 10, 3, "e3")
    draw_rect_px(img, emi, ox + 5, oy + 6, 2, 5, "e4")

    ox, oy = tile_xy(28)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_rect_px(img, emi, ox + 2, oy + 6, 12, 9, "S")
    draw_rect_px(img, emi, ox + 3, oy + 4, 10, 3, "L")
    draw_rect_px(img, emi, ox + 5, oy + 8, 6, 4, "t3", glow=True)

    ox, oy = tile_xy(29)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_ellipse_px(img, emi, ox + 8, oy + 8, 5, 6, "e2", glow=True)
    draw_ellipse_px(img, emi, ox + 8, oy + 8, 3, 4, "e3", glow=True)
    draw_ellipse_px(img, emi, ox + 8, oy + 7, 2, 2, "e4", glow=True)

    ox, oy = tile_xy(30)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_rect_px(img, emi, ox + 7, oy + 6, 2, 9, "b0")
    draw_rect_px(img, emi, ox + 5, oy + 2, 6, 5, "b1")
    draw_rect_px(img, emi, ox + 6, oy + 3, 4, 3, "e4", glow=True)

    ox, oy = tile_xy(31)
    draw_rect_px(img, emi, ox, oy, 16, 16, "g2")
    draw_rect_px(img, emi, ox + 2, oy + 4, 3, 10, "b1")
    draw_rect_px(img, emi, ox + 11, oy + 4, 3, 10, "b1")
    draw_rect_px(img, emi, ox, oy + 6, 16, 2, "b2")
    draw_rect_px(img, emi, ox, oy + 10, 16, 2, "b2")
    draw_rect_px(img, emi, ox, oy + 6, 16, 1, "b3")

    norm, emi = generate_normal_and_emissive(img, emi)
    img.save(os.path.join(OUT_DIR, "oakhaven_tiles.png"))
    norm.save(os.path.join(OUT_DIR, "oakhaven_tiles_normal.png"))
    emi.save(os.path.join(OUT_DIR, "oakhaven_tiles_emissive.png"))

def draw_humanoid(frame_img, frame_emi, dir_idx, step, hair="b2", cloak=("c0", "c1", "c2"), scarf=None, lantern=True):
    bob = -1 if step in (1, 3) else 0
    l_leg = 1 if step == 1 else (-1 if step == 3 else 0)
    r_leg = -l_leg
    draw_rect_px(frame_img, frame_emi, 5, 19 + l_leg, 3, 3, "b0")
    draw_rect_px(frame_img, frame_emi, 8, 19 + r_leg, 3, 3, "b0")
    draw_rect_px(frame_img, frame_emi, 4, 11 + bob, 8, 9, cloak[1])
    draw_rect_px(frame_img, frame_emi, 4, 11 + bob, 2, 9, cloak[0])
    draw_rect_px(frame_img, frame_emi, 10, 12 + bob, 2, 7, cloak[2])
    draw_rect_px(frame_img, frame_emi, 4, 16 + bob, 8, 1, "b0")
    put_px(frame_img, frame_emi, 8, 16 + bob, "e3")
    if scarf: draw_rect_px(frame_img, frame_emi, 4, 10 + bob, 8, 2, scarf)
    draw_ellipse_px(frame_img, frame_emi, 8, 7 + bob, 4, 4, "sk1")
    draw_rect_px(frame_img, frame_emi, 5, 4 + bob, 6, 3, hair)
    draw_rect_px(frame_img, frame_emi, 4, 5 + bob, 8, 2, hair)
    if dir_idx == 0:
        put_px(frame_img, frame_emi, 6, 8 + bob, "K")
        put_px(frame_img, frame_emi, 10, 8 + bob, "K")
        put_px(frame_img, frame_emi, 7, 7 + bob, "sk2")
    elif dir_idx == 1:
        draw_rect_px(frame_img, frame_emi, 4, 4 + bob, 8, 6, hair)
    elif dir_idx == 2:
        draw_rect_px(frame_img, frame_emi, 6, 4 + bob, 6, 5, hair)
        put_px(frame_img, frame_emi, 5, 8 + bob, "K")
    else:
        draw_rect_px(frame_img, frame_emi, 4, 4 + bob, 6, 5, hair)
        put_px(frame_img, frame_emi, 10, 8 + bob, "K")
    if lantern:
        lx = 12 if dir_idx in (0, 3, 1) else 1
        ly = 13 + bob + (1 if step == 2 else 0)
        draw_rect_px(frame_img, frame_emi, lx, ly, 3, 4, "b1")
        put_px(frame_img, frame_emi, lx + 1, ly + 1, "e4", glow=True)
        put_px(frame_img, frame_emi, lx + 1, ly + 2, "e3", glow=True)
    add_outline(frame_img)

def build_rowan_sheet():
    sheet = Image.new("RGBA", (64, 96), (0, 0, 0, 0))
    emi = Image.new("RGBA", (64, 96), (0, 0, 0, 0))
    for d in range(4):
        for f in range(4):
            fi, fe = Image.new("RGBA", (16, 24), (0, 0, 0, 0)), Image.new("RGBA", (16, 24), (0, 0, 0, 0))
            draw_humanoid(fi, fe, d, f, hair="b2", cloak=("c0", "c1", "c2"), scarf="e2", lantern=True)
            sheet.paste(fi, (f * 16, d * 24))
            emi.paste(fe, (f * 16, d * 24))
    norm, emi = generate_normal_and_emissive(sheet, emi)
    sheet.save(os.path.join(OUT_DIR, "rowan_sheet.png"))
    norm.save(os.path.join(OUT_DIR, "rowan_sheet_normal.png"))
    emi.save(os.path.join(OUT_DIR, "rowan_sheet_emissive.png"))

def build_npcs_sheet():
    sheet = Image.new("RGBA", (64, 24), (0, 0, 0, 0))
    emi = Image.new("RGBA", (64, 24), (0, 0, 0, 0))
    for i, (hair, cloak, scarf) in enumerate([("L", ("r0","r1","r2"), "b4"), ("D", ("t0","t1","t2"), "r1"), ("b0", ("b1","b2","b3"), "e3")]):
        fi, fe = Image.new("RGBA", (16, 24), (0, 0, 0, 0)), Image.new("RGBA", (16, 24), (0, 0, 0, 0))
        draw_humanoid(fi, fe, 0, 0, hair=hair, cloak=cloak, scarf=scarf, lantern=False)
        sheet.paste(fi, (i * 16, 0))
        emi.paste(fe, (i * 16, 0))
    fi, fe = Image.new("RGBA", (16, 24), (0, 0, 0, 0)), Image.new("RGBA", (16, 24), (0, 0, 0, 0))
    draw_ellipse_px(fi, fe, 8, 12, 5, 7, "e2", glow=True)
    draw_ellipse_px(fi, fe, 8, 12, 3, 5, "e3", glow=True)
    draw_ellipse_px(fi, fe, 8, 11, 2, 2, "e4", glow=True)
    sheet.paste(fi, (48, 0))
    emi.paste(fe, (48, 0))
    norm, emi = generate_normal_and_emissive(sheet, emi)
    sheet.save(os.path.join(OUT_DIR, "npcs_sheet.png"))
    norm.save(os.path.join(OUT_DIR, "npcs_sheet_normal.png"))
    emi.save(os.path.join(OUT_DIR, "npcs_sheet_emissive.png"))

def draw_kindred(idx, frame):
    img = Image.new("RGBA", (48, 48), (0, 0, 0, 0))
    emi = Image.new("RGBA", (48, 48), (0, 0, 0, 0))
    bob = -2 if frame == 1 else 0
    if idx == 0:
        draw_ellipse_px(img, emi, 35, 25 + bob, 8, 10, "e1", glow=True)
        draw_ellipse_px(img, emi, 36, 22 + bob, 6, 8, "e2", glow=True)
        draw_ellipse_px(img, emi, 36, 20 + bob - frame, 4, 5, "e3", glow=True)
        draw_ellipse_px(img, emi, 35, 19 + bob - frame, 2, 3, "e4", glow=True)
        draw_ellipse_px(img, emi, 23, 31 + bob, 10, 7, "e1")
        draw_ellipse_px(img, emi, 21, 30 + bob, 7, 5, "e2")
        draw_rect_px(img, emi, 15, 34, 4, 8, "D")
        draw_rect_px(img, emi, 26, 34, 4, 8, "D")
        draw_ellipse_px(img, emi, 18, 29 + bob, 5, 5, "b4")
        draw_ellipse_px(img, emi, 18, 20 + bob, 8, 7, "e2")
        draw_ellipse_px(img, emi, 17, 22 + bob, 6, 4, "b4")
        for dy in range(7):
            draw_rect_px(img, emi, 12 + dy // 2, 10 + dy + bob, 4 - dy // 2, 1, "D")
            draw_rect_px(img, emi, 21, 10 + dy + bob, 4 - dy // 2, 1, "D")
        draw_rect_px(img, emi, 14, 19 + bob, 2, 3, "K"); put_px(img, emi, 14, 19 + bob, "e4", glow=True)
        draw_rect_px(img, emi, 20, 19 + bob, 2, 3, "K"); put_px(img, emi, 20, 19 + bob, "e4", glow=True)
    elif idx == 1:
        draw_ellipse_px(img, emi, 34, 30 + bob, 9, 5, "t2")
        draw_ellipse_px(img, emi, 38, 25 + bob - frame, 5, 6, "t3", glow=True)
        draw_ellipse_px(img, emi, 39, 23 + bob - frame, 2, 3, "t4", glow=True)
        draw_ellipse_px(img, emi, 22, 30 + bob, 11, 7, "t2")
        draw_ellipse_px(img, emi, 21, 32 + bob, 8, 4, "t4")
        draw_rect_px(img, emi, 14, 35, 4, 6, "t1"); draw_rect_px(img, emi, 26, 35, 4, 6, "t1")
        draw_ellipse_px(img, emi, 16, 21 + bob, 8, 7, "t2"); draw_ellipse_px(img, emi, 15, 20 + bob, 5, 4, "t3")
        for fx, fy in [(7,17),(6,21),(8,25),(24,17),(25,21)]:
            draw_ellipse_px(img, emi, fx, fy + bob, 3, 2, "t3", glow=True)
            put_px(img, emi, fx, fy + bob, "t4", glow=True)
        draw_rect_px(img, emi, 12, 20 + bob, 2, 3, "K"); put_px(img, emi, 12, 20 + bob, "t4", glow=True)
        draw_rect_px(img, emi, 18, 20 + bob, 2, 3, "K"); put_px(img, emi, 18, 20 + bob, "t4", glow=True)
    elif idx == 2:
        for ax, ay in [(14,9),(12,7),(16,11),(34,9),(36,7),(32,11)]:
            draw_ellipse_px(img, emi, ax, ay + bob - frame, 2, 2, "g4", glow=True)
        draw_rect_px(img, emi, 15, 11 + bob, 2, 6, "b2"); draw_rect_px(img, emi, 31, 11 + bob, 2, 6, "b2")
        draw_ellipse_px(img, emi, 24, 32 + bob, 11, 10, "g1")
        draw_ellipse_px(img, emi, 24, 31 + bob, 9, 8, "g2")
        draw_ellipse_px(img, emi, 22, 29 + bob, 5, 4, "g3")
        draw_rect_px(img, emi, 18, 39, 4, 4, "b1"); draw_rect_px(img, emi, 26, 39, 4, 4, "b1")
        draw_ellipse_px(img, emi, 24, 21 + bob, 9, 6, "b1")
        draw_ellipse_px(img, emi, 24, 16 + bob, 11, 6, "b2")
        draw_ellipse_px(img, emi, 22, 14 + bob, 7, 3, "b3")
        draw_rect_px(img, emi, 23, 9 + bob, 2, 4, "b0")
        draw_rect_px(img, emi, 19, 21 + bob, 3, 2, "e4", glow=True)
        draw_rect_px(img, emi, 26, 21 + bob, 3, 2, "e4", glow=True)
    elif idx == 3:
        draw_ellipse_px(img, emi, 10, 18 + bob + frame, 3, 3, "v3", glow=True)
        draw_ellipse_px(img, emi, 38, 16 + bob - frame, 3, 3, "v3", glow=True)
        draw_ellipse_px(img, emi, 13, 26 + bob, 8, 10, "v1"); draw_ellipse_px(img, emi, 35, 26 + bob, 8, 10, "v1")
        draw_ellipse_px(img, emi, 13, 24 + bob, 4, 5, "v2"); draw_ellipse_px(img, emi, 35, 24 + bob, 4, 5, "v2")
        draw_ellipse_px(img, emi, 24, 24 + bob, 9, 12, "v0")
        draw_ellipse_px(img, emi, 24, 22 + bob, 7, 8, "v1")
        draw_ellipse_px(img, emi, 24, 22 + bob, 5, 5, "K")
        draw_rect_px(img, emi, 20, 21 + bob, 3, 2, "v3", glow=True)
        draw_rect_px(img, emi, 25, 21 + bob, 3, 2, "v3", glow=True)
    elif idx == 4:
        draw_ellipse_px(img, emi, 13, 22 + bob - frame * 2, 10, 5, "t2")
        draw_ellipse_px(img, emi, 35, 22 + bob - frame * 2, 10, 5, "t2")
        draw_ellipse_px(img, emi, 10, 20 + bob - frame * 2, 5, 3, "W")
        draw_ellipse_px(img, emi, 38, 20 + bob - frame * 2, 5, 3, "W")
        draw_ellipse_px(img, emi, 24, 27 + bob, 7, 9, "t1")
        draw_ellipse_px(img, emi, 24, 29 + bob, 5, 6, "W")
        draw_ellipse_px(img, emi, 24, 17 + bob, 6, 6, "t2")
        draw_rect_px(img, emi, 23, 18 + bob, 3, 2, "e3")
        put_px(img, emi, 21, 16 + bob, "e4", glow=True); put_px(img, emi, 27, 16 + bob, "e4", glow=True)
    else:
        for deg in range(0, 360, 45):
            rad = math.radians(deg + frame * 22)
            draw_rect_px(img, emi, int(24 + math.cos(rad) * 14) - 2, int(25 + bob + math.sin(rad) * 14) - 2, 5, 5, "b2")
        draw_ellipse_px(img, emi, 24, 25 + bob, 12, 12, "b1")
        draw_ellipse_px(img, emi, 24, 25 + bob, 10, 10, "b3")
        draw_ellipse_px(img, emi, 24, 25 + bob, 6, 6, "D")
        draw_ellipse_px(img, emi, 24, 25 + bob, 4, 4, "t3", glow=True)
        draw_ellipse_px(img, emi, 24, 25 + bob, 2, 2, "t4", glow=True)
        draw_rect_px(img, emi, 19, 10 + bob, 10, 4, "e3")
    add_outline(img)
    return img, emi

def build_kindreds_sheet():
    sheet = Image.new("RGBA", (288, 96), (0, 0, 0, 0))
    emi = Image.new("RGBA", (288, 96), (0, 0, 0, 0))
    for k in range(6):
        for f in range(2):
            ki, ke = draw_kindred(k, f)
            sheet.paste(ki, (k * 48, f * 48))
            emi.paste(ke, (k * 48, f * 48))
    norm, emi = generate_normal_and_emissive(sheet, emi)
    sheet.save(os.path.join(OUT_DIR, "kindreds_sheet.png"))
    norm.save(os.path.join(OUT_DIR, "kindreds_sheet_normal.png"))
    emi.save(os.path.join(OUT_DIR, "kindreds_sheet_emissive.png"))

def build_launcher_icon():
    base = Image.new("RGBA", (32, 32), PAL["v0"])
    emi = Image.new("RGBA", (32, 32), (0, 0, 0, 0))
    for y in range(32):
        draw_rect_px(base, emi, 0, y, 32, 1, "v0" if y < 12 else ("c0" if y < 22 else "g0"))
    draw_ellipse_px(base, emi, 16, 17, 11, 11, "e1")
    draw_ellipse_px(base, emi, 16, 17, 8, 8, "e2")
    draw_ellipse_px(base, emi, 16, 17, 5, 5, "e3")
    draw_rect_px(base, emi, 13, 5, 6, 2, "b3")
    draw_rect_px(base, emi, 11, 8, 10, 3, "b2")
    draw_rect_px(base, emi, 10, 11, 12, 12, "b1")
    draw_rect_px(base, emi, 12, 12, 8, 10, "e3")
    draw_rect_px(base, emi, 13, 13, 6, 8, "e4")
    draw_rect_px(base, emi, 15, 11, 2, 12, "b0")
    draw_rect_px(base, emi, 10, 23, 12, 3, "b2")
    draw_rect_px(base, emi, 12, 26, 8, 2, "b1")
    base.resize((512, 512), Image.Resampling.NEAREST).save(os.path.join(OUT_DIR, "launcher_icon.png"))

if __name__ == "__main__":
    build_tileset()
    build_rowan_sheet()
    build_npcs_sheet()
    build_kindreds_sheet()
    build_launcher_icon()
    print("Generated all Lanternbound Kestrel-48 assets.")
