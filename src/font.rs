// 4x6 bitmap font for ASCII 32-95 (space through underscore)
// Each character is 4 columns x 6 rows, packed as 3 bytes (4 bits per row, 6 rows = 24 bits)
// Bit layout: each byte has 2 rows, high nibble = top row, low nibble = bottom row
// Within a nibble, bit3=leftmost pixel, bit0=rightmost pixel

const FONT_DATA: [u8; 192] = [
    // ' ' (32)
    0x00, 0x00, 0x00,
    // '!' (33)
    0x44, 0x44, 0x04,
    // '"' (34)
    0xAA, 0x00, 0x00,
    // '#' (35)
    0xAF, 0xAF, 0xA0,
    // '$' (36)
    0x4E, 0xC7, 0xC4,
    // '%' (37)
    0x92, 0x44, 0x92,
    // '&' (38)
    0x4A, 0x4A, 0xD0,
    // '\'' (39)
    0x44, 0x00, 0x00,
    // '(' (40)
    0x24, 0x44, 0x20,
    // ')' (41)
    0x42, 0x22, 0x40,
    // '*' (42)
    0x0A, 0x4A, 0x00,
    // '+' (43)
    0x04, 0xE4, 0x00,
    // ',' (44)
    0x00, 0x00, 0x24,
    // '-' (45)
    0x00, 0x0E, 0x00,
    // '.' (46)
    0x00, 0x00, 0x04,
    // '/' (47)
    0x12, 0x24, 0x48,
    // '0' (48)
    0x6B, 0xDB, 0x60,
    // '1' (49)
    0x4C, 0x44, 0xE0,
    // '2' (50)
    0x61, 0x24, 0xF0,
    // '3' (51)
    0xE1, 0x61, 0xE0,
    // '4' (52)
    0x9B, 0xF1, 0x10,
    // '5' (53)
    0xF8, 0xE1, 0xE0,
    // '6' (54)
    0x68, 0xE9, 0x60,
    // '7' (55)
    0xF1, 0x24, 0x40,
    // '8' (56)
    0x69, 0x69, 0x60,
    // '9' (57)
    0x69, 0x71, 0x60,
    // ':' (58)
    0x00, 0x40, 0x40,
    // ';' (59)
    0x00, 0x40, 0x48,
    // '<' (60)
    0x12, 0x42, 0x10,
    // '=' (61)
    0x00, 0xE0, 0xE0,
    // '>' (62)
    0x84, 0x24, 0x80,
    // '?' (63)
    0x69, 0x20, 0x20,
    // '@' (64)
    0x69, 0xB8, 0x60,
    // 'A' (65)
    0x69, 0xF9, 0x90,
    // 'B' (66)
    0xE9, 0xE9, 0xE0,
    // 'C' (67)
    0x69, 0x89, 0x60,
    // 'D' (68)
    0xE9, 0x99, 0xE0,
    // 'E' (69)
    0xF8, 0xE8, 0xF0,
    // 'F' (70)
    0xF8, 0xE8, 0x80,
    // 'G' (71)
    0x69, 0xB9, 0x60,
    // 'H' (72)
    0x99, 0xF9, 0x90,
    // 'I' (73)
    0xE4, 0x44, 0xE0,
    // 'J' (74)
    0x71, 0x19, 0x60,
    // 'K' (75)
    0x9A, 0xCA, 0x90,
    // 'L' (76)
    0x88, 0x88, 0xF0,
    // 'M' (77)
    0x9F, 0x99, 0x90,
    // 'N' (78)
    0x9D, 0xB9, 0x90,
    // 'O' (79)
    0x69, 0x99, 0x60,
    // 'P' (80)
    0xE9, 0xE8, 0x80,
    // 'Q' (81)
    0x69, 0x9B, 0x70,
    // 'R' (82)
    0xE9, 0xEA, 0x90,
    // 'S' (83)
    0x69, 0x61, 0x60,
    // 'T' (84)
    0xE4, 0x44, 0x40,
    // 'U' (85)
    0x99, 0x99, 0x60,
    // 'V' (86)
    0x99, 0x9A, 0x40,
    // 'W' (87)
    0x99, 0x9F, 0x90,
    // 'X' (88)
    0x96, 0x69, 0x90,
    // 'Y' (89)
    0x99, 0x74, 0x40,
    // 'Z' (90)
    0xF1, 0x24, 0xF0,
    // '[' (91)
    0x64, 0x44, 0x60,
    // '\\' (92)
    0x84, 0x42, 0x10,
    // ']' (93)
    0x62, 0x22, 0x60,
    // '^' (94)
    0x4A, 0x00, 0x00,
    // '_' (95)
    0x00, 0x00, 0x0F,
];

pub fn draw_char(buf: &mut [u32], buf_w: usize, ch: u8, x: usize, y: usize, color: u32) {
    if ch < 32 || ch > 95 {
        return;
    }
    let idx = (ch - 32) as usize * 3;
    if idx + 2 >= FONT_DATA.len() {
        return;
    }
    let b0 = FONT_DATA[idx];
    let b1 = FONT_DATA[idx + 1];
    let b2 = FONT_DATA[idx + 2];

    // Unpack 6 rows of 4 bits each from 3 bytes
    let rows: [u8; 6] = [
        (b0 >> 4) & 0x0F,
        b0 & 0x0F,
        (b1 >> 4) & 0x0F,
        b1 & 0x0F,
        (b2 >> 4) & 0x0F,
        b2 & 0x0F,
    ];

    for (row, &bits) in rows.iter().enumerate() {
        let py = y + row;
        if py >= buf.len() / buf_w {
            break;
        }
        for col in 0..4u8 {
            if bits & (8 >> col) != 0 {
                let px = x + col as usize;
                if px < buf_w {
                    buf[py * buf_w + px] = color;
                }
            }
        }
    }
}

pub fn draw_text(buf: &mut [u32], buf_w: usize, text: &str, x: usize, y: usize, color: u32) {
    for (i, ch) in text.bytes().enumerate() {
        let upper = if ch >= b'a' && ch <= b'z' {
            ch - 32
        } else {
            ch
        };
        draw_char(buf, buf_w, upper, x + i * 5, y, color);
    }
}
