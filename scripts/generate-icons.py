import math
import os
import struct
import zlib


def write_png(path: str, width: int, height: int, rgba: bytearray) -> None:
    def chunk(tag: bytes, data: bytes) -> bytes:
        return (
            struct.pack(">I", len(data))
            + tag
            + data
            + struct.pack(">I", zlib.crc32(tag + data) & 0xFFFFFFFF)
        )

    raw = bytearray()
    stride = width * 4
    for y in range(height):
        raw.append(0)
        raw.extend(rgba[y * stride : (y + 1) * stride])

    ihdr = struct.pack(">IIBBBBB", width, height, 8, 6, 0, 0, 0)
    idat = zlib.compress(bytes(raw), 9)
    png = b"\x89PNG\r\n\x1a\n" + chunk(b"IHDR", ihdr) + chunk(b"IDAT", idat) + chunk(b"IEND", b"")
    os.makedirs(os.path.dirname(path), exist_ok=True)
    with open(path, "wb") as f:
        f.write(png)


def write_ico(path: str, frames: list[tuple[int, bytes]]) -> None:
    count = len(frames)
    header = struct.pack("<HHH", 0, 1, count)
    offset = 6 + 16 * count
    entries = bytearray()
    payload = bytearray()
    for size, png_bytes in frames:
        dim = 0 if size >= 256 else size
        entries.extend(struct.pack("<BBBBHHII", dim, dim, 0, 0, 1, 32, len(png_bytes), offset))
        payload.extend(png_bytes)
        offset += len(png_bytes)
    with open(path, "wb") as f:
        f.write(header + entries + payload)


def point_in_poly(x: float, y: float, poly: list[tuple[float, float]]) -> bool:
    inside = False
    n = len(poly)
    j = n - 1
    for i in range(n):
        xi, yi = poly[i]
        xj, yj = poly[j]
        if ((yi > y) != (yj > y)) and (x < (xj - xi) * (y - yi) / (yj - yi + 1e-12) + xi):
            inside = not inside
        j = i
    return inside


STEM_POLY = [(39.5, 19.5), (41.8, 14.2), (44.8, 15.1), (42.2, 20.8)]
CAP_BASE_POLY = [(19.0, 26.0), (24.0, 20.0), (35.0, 16.0), (42.0, 19.0), (47.0, 26.0), (44.0, 31.0), (20.0, 28.0)]
CAP_LIGHT_POLY = [(24.0, 20.0), (35.0, 16.0), (37.0, 24.0), (27.0, 24.0)]
CAP_DARK_POLY = [(37.0, 24.0), (42.0, 19.0), (47.0, 26.0), (44.0, 31.0), (33.0, 29.0)]
NUT_LEFT_POLY = [(21.0, 29.0), (33.0, 31.0), (26.0, 48.0), (18.0, 41.0)]
NUT_RIGHT_POLY = [(33.0, 31.0), (44.0, 32.0), (39.0, 46.0), (26.0, 48.0)]


def render_scrat_logo3(size: int) -> bytearray:
    buf = bytearray(size * size * 4)
    samples = 4
    inv_s = 1.0 / (samples * samples)

    for py in range(size):
        for px in range(size):
            r_acc = g_acc = b_acc = a_acc = 0.0
            for sy in range(samples):
                for sx in range(samples):
                    u = (px + (sx + 0.5) / samples) / size * 64.0
                    v = (py + (sy + 0.5) / samples) / size * 64.0

                    dx = max(abs(u - 32.0) - 22.0, 0.0)
                    dy = max(abs(v - 32.0) - 22.0, 0.0)
                    dist_bg = math.hypot(dx, dy) - 8.0
                    if dist_bg > 0.0:
                        continue

                    if dist_bg > -1.4:
                        # Subtle crisp rim
                        bg_r, bg_g, bg_b = 58.0, 62.0, 66.0
                    else:
                        bg_r, bg_g, bg_b = 27.0, 30.0, 32.0

                    if point_in_poly(u, v, STEM_POLY) or point_in_poly(u, v, NUT_LEFT_POLY):
                        r_acc += 255.0
                        g_acc += 255.0
                        b_acc += 255.0
                    elif point_in_poly(u, v, NUT_RIGHT_POLY):
                        r_acc += 212.0
                        g_acc += 212.0
                        b_acc += 216.0
                    elif point_in_poly(u, v, CAP_LIGHT_POLY):
                        r_acc += 110.0
                        g_acc += 231.0
                        b_acc += 183.0
                    elif point_in_poly(u, v, CAP_DARK_POLY):
                        r_acc += 5.0
                        g_acc += 150.0
                        b_acc += 105.0
                    elif point_in_poly(u, v, CAP_BASE_POLY):
                        r_acc += 52.0
                        g_acc += 211.0
                        b_acc += 153.0
                    else:
                        r_acc += bg_r
                        g_acc += bg_g
                        b_acc += bg_b
                    a_acc += 1.0

            idx = (py * size + px) * 4
            if a_acc > 0.0:
                buf[idx] = min(255, int(r_acc / a_acc))
                buf[idx + 1] = min(255, int(g_acc / a_acc))
                buf[idx + 2] = min(255, int(b_acc / a_acc))
                buf[idx + 3] = min(255, int(a_acc * inv_s * 255.0))
    return buf


def main() -> None:
    out_dir = os.path.join("src-tauri", "icons")
    os.makedirs(out_dir, exist_ok=True)

    for size, name in [
        (32, "32x32.png"),
        (128, "128x128.png"),
        (256, "128x128@2x.png"),
        (32, "tray.png"),
    ]:
        write_png(os.path.join(out_dir, name), size, size, render_scrat_logo3(size))

    frames = []
    for name, sz in [("32x32.png", 32), ("128x128.png", 128)]:
        with open(os.path.join(out_dir, name), "rb") as f:
            frames.append((sz, f.read()))
    write_ico(os.path.join(out_dir, "icon.ico"), frames)
    print("Generated Logo 3 Scrat icons in", out_dir)


if __name__ == "__main__":
    main()
