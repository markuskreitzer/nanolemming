// Terrain palette indices: 0=air, 1-6=terrain colors, 7=steel
// Each style has its own color mapping for terrain types 1-6.

// Sky gradient: (top_color, bottom_color) per style
pub const SKY_GRADIENTS: [(u32, u32); 5] = [
    (0x000830, 0x102060), // dirt: deep night blue
    (0x0A0028, 0x1A1050), // crystal: deep purple-blue
    (0x200000, 0x401008), // fire: dark red to orange-black
    (0x001020, 0x082838), // pillar: dark teal gradient
    (0x081830, 0x284060), // snow: steel blue gradient
];

pub const TERRAIN_PALETTES: [[u32; 7]; 5] = [
    // Style 0: Dirt/Earth - warm browns with lush grass
    [
        0x000000,
        0x5C3317, // dark earth
        0x7A4B2A, // rich brown
        0x966B3D, // sandy brown
        0x3A8C2A, // vibrant grass
        0x2D6B1E, // dark grass
        0x8B8178, // warm stone
    ],
    // Style 1: Crystal/Ice - luminous blues and purples
    [
        0x000000,
        0x2838AA, // deep crystal
        0x4060DD, // bright crystal
        0x6888FF, // glowing blue
        0xAA88FF, // purple crystal
        0x5070CC, // mid crystal
        0xC0D0F0, // white ice
    ],
    // Style 2: Fire/Lava - deep reds and oranges
    [
        0x000000,
        0x6B1000, // dark magma
        0xA02010, // deep red
        0xCC4400, // hot orange
        0xFF7700, // bright flame
        0x501000, // cooled lava
        0x383030, // dark ash
    ],
    // Style 3: Pillar/Stone - ancient marble with moss
    [
        0x000000,
        0x606858, // weathered stone
        0x808878, // light stone
        0x9AA898, // pale marble
        0x506848, // mossy stone
        0x687860, // aged stone
        0xB0B8A8, // bright marble
    ],
    // Style 4: Snow/Ice - whites and pale blues
    [
        0x000000,
        0xD8E4F0, // fresh snow
        0xC0D0E0, // packed snow
        0xA8B8CC, // shaded snow
        0xE8F0FF, // gleaming white
        0x7088A0, // deep ice
        0x90A8CC, // glacier blue
    ],
];

pub const STEEL_COLOR: u32 = 0x707888;

// Lemming colors
pub const LEMMING_HAIR: u32 = 0x00DD44;
pub const LEMMING_SKIN: u32 = 0xF0C088;
pub const LEMMING_BODY: u32 = 0x4466DD;
pub const LEMMING_FEET: u32 = 0x3355AA;

// UI colors
pub const UI_BG: u32 = 0x1A1A2C;
pub const UI_TEXT: u32 = 0xCCCCCC;
pub const UI_TEXT_HIGHLIGHT: u32 = 0xFFFF88;
pub const UI_SELECTED: u32 = 0xFFFFFF;
pub const UI_BUTTON_BG: u32 = 0x3A3A55;
pub const UI_BUTTON_HOVER: u32 = 0x505080;

// Entry/exit colors
pub const ENTRY_COLOR: u32 = 0x886644;
pub const EXIT_COLOR: u32 = 0x44CC44;

// Cursor
pub const CURSOR_COLOR: u32 = 0xFFFFFF;

// Indexed color palette for sprites
pub const SPRITE_PALETTE: [u32; 5] = [
    0x00000000,
    LEMMING_HAIR,
    LEMMING_BODY,
    LEMMING_SKIN,
    LEMMING_FEET,
];
