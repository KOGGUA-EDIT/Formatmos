import math
from PIL import Image, ImageDraw, ImageFilter

def draw_formatmos_icon(size):
    # Oversample by 4x for supersampled anti-aliasing
    scale = 4
    w = size * scale
    h = size * scale
    
    img = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    draw = ImageDraw.Draw(img)
    
    # Margin and squircle bounds
    pad = int(w * 0.08)
    rect = [pad, pad, w - pad, h - pad]
    radius = int(w * 0.24)
    
    # Outer subtle shadow
    shadow = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    sdraw = ImageDraw.Draw(shadow)
    sdraw.rounded_rectangle(rect, radius=radius, fill=(0, 0, 0, 120))
    shadow = shadow.filter(ImageFilter.GaussianBlur(int(scale * 3)))
    img.paste(shadow, (0, int(scale * 1.5)), shadow)
    
    # Background squircle: Dark M3 Surface/Container Gradient
    # From top #332D41 to bottom #1D192B
    bg_card = Image.new('RGBA', (w, h), (0, 0, 0, 0))
    bdraw = ImageDraw.Draw(bg_card)
    bdraw.rounded_rectangle(rect, radius=radius, fill=(43, 35, 58, 255))
    
    # Highlight accent ring / outline inside
    inner_rect = [pad + int(scale * 1.5), pad + int(scale * 1.5), w - pad - int(scale * 1.5), h - pad - int(scale * 1.5)]
    bdraw.rounded_rectangle(inner_rect, radius=radius - int(scale * 1.5), outline=(130, 110, 170, 70), width=int(scale * 1.5))
    
    img = Image.alpha_composite(img, bg_card)
    draw = ImageDraw.Draw(img)
    
    # Draw M3 Conversion Glyphs (Two curved stylized flow arrows forming a dynamic cycle)
    cx, cy = w / 2, h / 2
    r = w * 0.23
    
    # Primary accent color: #D0BCFF (M3 Primary Light Purple)
    primary_col = (208, 188, 255, 255)
    # Secondary accent color: #CCC2DC
    secondary_col = (232, 222, 248, 255)
    
    # Top arc & arrow
    arc_box = [cx - r, cy - r, cx + r, cy + r]
    arc_w = int(scale * 4.8)
    
    # Draw upper arc from 200 deg to 340 deg
    draw.arc(arc_box, start=195, end=345, fill=primary_col, width=arc_w)
    # Top arrow head pointing right-down at ~345 deg
    angle_rad = math.radians(345)
    ax = cx + r * math.cos(angle_rad)
    ay = cy + r * math.sin(angle_rad)
    
    ah_len = int(scale * 8)
    draw.polygon([
        (ax + ah_len * 0.4, ay + ah_len * 0.9),
        (ax + ah_len * 1.1, ay - ah_len * 0.4),
        (ax - ah_len * 0.5, ay - ah_len * 0.1),
    ], fill=primary_col)
    
    # Lower arc from 15 deg to 165 deg
    draw.arc(arc_box, start=15, end=165, fill=secondary_col, width=arc_w)
    # Bottom arrow head pointing left-up at ~165 deg
    angle_rad2 = math.radians(165)
    bx = cx + r * math.cos(angle_rad2)
    by = cy + r * math.sin(angle_rad2)
    draw.polygon([
        (bx - ah_len * 0.4, by - ah_len * 0.9),
        (bx - ah_len * 1.1, by + ah_len * 0.4),
        (bx + ah_len * 0.5, by + ah_len * 0.1),
    ], fill=secondary_col)
    
    # Center media diamond / dot
    center_r = int(scale * 3.0)
    draw.ellipse([cx - center_r, cy - center_r, cx + center_r, cy + center_r], fill=(255, 255, 255, 240))
    
    # Downsample with Lanczos for crisp icon edges
    return img.resize((size, size), Image.Resampling.LANCZOS)

def generate_ico(out_path):
    sizes = [256, 128, 64, 48, 32, 16]
    images = [draw_formatmos_icon(s) for s in sizes]
    images[0].save(
        out_path,
        format='ICO',
        sizes=[(s, s) for s in sizes],
        append_images=images[1:]
    )
    # Also save a 256 png for preview/assets
    images[0].save(out_path.replace('.ico', '.png'), format='PNG')
    print(f"Generated {out_path} with sizes: {sizes}")

if __name__ == '__main__':
    generate_ico(r'D:\app edit\Formatmos\assets\icons\formatmos.ico')
