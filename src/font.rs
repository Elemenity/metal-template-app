use crate::BitBuffer;

const SMALL_CHARSET: &[u8] = b"0123456789ABCDEFGHIJKLMNOPQRSTUVWXYZ* _:#<>";
const FONT_CHARS: usize = SMALL_CHARSET.len();  // digits+alpha+block+space+underscore+colon> only
// 8x8, msb drawn towards the left.
// The two most-significant bits are not drawn.
const FONT_SM_HEIGHT: usize = 8;
const FONT_SM_WIDTH: usize = 8;
const FONT_SM : [[u8; FONT_SM_HEIGHT]; FONT_CHARS] = [
    [  // 0
        0b0111_1110,
        0b1000_0011,
        0b1000_0101,
        0b1000_1001,
        0b1001_0001,
        0b1010_0001,
        0b1000_0001,
        0b0111_1110,
    ],
    [  // 1
        0b0001_1000,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0111_1110,
    ],
    [  // 2
        0b0011_1100,
        0b0100_0010,
        0b0000_0010,
        0b0000_0100,
        0b0000_1000,
        0b0001_0000,
        0b0010_0000,
        0b0111_1110,
    ],
    [ // 3
        0b0111_1110,
        0b0000_0001,
        0b0000_0001,
        0b0111_1110,
        0b0000_0001,
        0b0000_0001,
        0b0000_0001,
        0b0111_1110,
    ],
    [ // 4
        0b0100_0001,
        0b0100_0001,
        0b0100_0001,
        0b0111_1111,
        0b0000_0001,
        0b0000_0001,
        0b0000_0001,
        0b0000_0001,
    ],
    [ // 5
        0b0111_1110,
        0b1000_0000,
        0b1000_0000,
        0b0111_1110,
        0b0000_0001,
        0b0000_0001,
        0b0000_0010,
        0b0111_1100,
    ],
    [ // 6
        0b0001_1100,
        0b0010_0000,
        0b0100_0000,
        0b0100_0000,
        0b0111_1110,
        0b0100_0001,
        0b0100_0001,
        0b0111_1110,
    ],
    [ // 7
        0b0111_1111,
        0b0000_0001,
        0b0000_0010,
        0b0000_0100,
        0b0000_1000,
        0b0001_0000,
        0b0010_0000,
        0b0100_0000,
    ],
    [ // 8
        0b0111_1110,
        0b1000_0001,
        0b1000_0001,
        0b0111_1110,
        0b1000_0001,
        0b1000_0001,
        0b1000_0001,
        0b0111_1110,
    ],
    [ // 9
        0b0111_1110,
        0b1000_0001,
        0b1000_0001,
        0b0111_1110,
        0b0000_0001,
        0b0000_0001,
        0b0000_0010,
        0b0111_1100,
    ],
    // A
    [
        0b0001_1000,
        0b0010_0100,
        0b0100_0010,
        0b0111_1110,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0000_0000,
    ],
    // B
    [
        0b0111_1100,
        0b0100_0010,
        0b0100_0010,
        0b0111_1100,
        0b0100_0010,
        0b0100_0010,
        0b0111_1100,
        0b0000_0000,
    ],
    // C
    [
        0b0011_1100,
        0b0100_0010,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0100_0010,
        0b0011_1100,
        0b0000_0000,
    ],
    // D
    [
        0b0111_1000,
        0b0100_0100,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0100,
        0b0111_1000,
        0b0000_0000,
    ],
    // E
    [
        0b0111_1110,
        0b0100_0000,
        0b0100_0000,
        0b0111_1100,
        0b0100_0000,
        0b0100_0000,
        0b0111_1110,
        0b0000_0000,
    ],
    // F
    [
        0b0111_1110,
        0b0100_0000,
        0b0100_0000,
        0b0111_1100,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0000_0000,
    ],
    // G
    [
        0b0011_1100,
        0b0100_0000,
        0b0100_0000,
        0b0101_1110,
        0b0100_0010,
        0b0100_0010,
        0b0011_1100,
        0b0000_0000,
    ],
    // H
    [
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0111_1110,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0000_0000,
    ],
    // I
    [
        0b0011_1100,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0011_1100,
        0b0000_0000,
    ],
    // J
    [
        0b0001_1110,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0000_1000,
        0b0100_1000,
        0b0011_0000,
        0b0000_0000,
    ],
    // K
    [
        0b0100_0100,
        0b0100_1000,
        0b0101_0000,
        0b0110_0000,
        0b0101_0000,
        0b0100_1000,
        0b0100_0100,
        0b0000_0000,
    ],
    // L
    [
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0111_1110,
        0b0000_0000,
    ],
    // M
    [
        0b0100_0010,
        0b0110_0110,
        0b0101_1010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0000_0000,
    ],
    // N
    [
        0b0100_0010,
        0b0110_0010,
        0b0101_0010,
        0b0100_1010,
        0b0100_0110,
        0b0100_0010,
        0b0100_0010,
        0b0000_0000,
    ],
    // O
    [
        0b0011_1100,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0011_1100,
        0b0000_0000,
    ],
    // P
    [
        0b0111_1100,
        0b0100_0010,
        0b0100_0010,
        0b0111_1100,
        0b0100_0000,
        0b0100_0000,
        0b0100_0000,
        0b0000_0000,
    ],
    // Q
    [
        0b0011_1100,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_1010,
        0b0100_0100,
        0b0011_1010,
        0b0000_0001,
    ],
    // R
    [
        0b0111_1100,
        0b0100_0010,
        0b0100_0010,
        0b0111_1100,
        0b0101_0000,
        0b0100_1000,
        0b0100_0100,
        0b0000_0000,
    ],
    // S
    [
        0b0011_1110,
        0b0100_0000,
        0b0100_0000,
        0b0011_1100,
        0b0000_0010,
        0b0000_0010,
        0b0111_1100,
        0b0000_0000,
    ],
    // T
    [
        0b0111_1110,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0000_0000,
    ],
    // U
    [
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0011_1100,
        0b0000_0000,
    ],
    // V
    [
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0010_0100,
        0b0010_0100,
        0b0001_1000,
        0b0000_0000,
    ],
    // W
    [
        0b0100_0010,
        0b0100_0010,
        0b0100_0010,
        0b0101_1010,
        0b0101_1010,
        0b0110_0110,
        0b0100_0010,
        0b0000_0000,
    ],
    // X
    [
        0b0100_0010,
        0b0100_0010,
        0b0010_0100,
        0b0001_1000,
        0b0010_0100,
        0b0100_0010,
        0b0100_0010,
        0b0000_0000,
    ],
    // Y
    [
        0b0100_0010,
        0b0100_0010,
        0b0010_0100,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0001_1000,
        0b0000_0000,
    ],
    // Z
    [
        0b0111_1110,
        0b0000_0100,
        0b0000_1000,
        0b0001_0000,
        0b0010_0000,
        0b0100_0000,
        0b0111_1110,
        0b0000_0000,
    ],
    [ // 26+10 = solid block (X)
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
        0b1111_1111,
    ],
    [ // 11 = empty block ( )
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0,
    ],
    [ // 12 = underscore / cursor (_)
        0,
        0,
        0,
        0,
        0,
        0,
        0,
        0xff,
    ],
    [  // 13 = colon
        0b00000000,
        0b00011000,
        0b00011000,
        0b00000000,
        0b00000000,
        0b00011000,
        0b00011000,
        0b00000000,
    ],
    [
        // #
        0b00100100,
        0b00100100,
        0b11111111,
        0b00100100,
        0b00100100,
        0b11111111,
        0b00100100,
        0b00100100,
    ],
    [
        // <
        0b0001_0000,
        0b0010_0000,
        0b0100_0000,
        0b1000_0000,

        0b1000_0000,
        0b0100_0000,
        0b0010_0000,
        0b0001_0000,
    ],
    [
        // >
        0b0000_1000,
        0b0000_0100,
        0b0000_0010,
        0b0000_0001,

        0b0000_0001,
        0b0000_0010,
        0b0000_0100,
        0b0000_1000,
    ],
];

#[derive(Debug,PartialEq,Clone)]
pub struct UpperLeft {
    pub top: usize,
    pub left: usize,
}
fn num_digits(num: usize) -> usize {
    let mut digits = 1;
    let mut power_ten = 10;
    while num >= power_ten {
        digits += 1;
        power_ten *= 10;
    }
    digits
}
#[test]
fn test_digits() {
    assert_eq!(1, num_digits(0));
    assert_eq!(1, num_digits(9));
    assert_eq!(2, num_digits(10));
    assert_eq!(2, num_digits(11));
    assert_eq!(2, num_digits(19));
    assert_eq!(2, num_digits(20));
    assert_eq!(2, num_digits(99));
    assert_eq!(3, num_digits(100));
}

pub trait Font {
    fn dims(&self) -> (usize, usize);
    fn charset(&self) -> &[u8];
    fn draw<'a>(&self, c: usize, pos: &UpperLeft, disp: &mut BitBuffer<'a>);
    fn draw_num<'a>(&self, num: usize, pos: &UpperLeft, disp: &mut BitBuffer<'a>) {
        let digits = num_digits(num);
        let (w,_h) = self.dims();
        let mut num = num;
        for i in 0 .. digits {
            let digit = num % 10;
            num /= 10;
            let nth = digits - 1 - i;
            self.draw(digit, &UpperLeft{
                left: pos.left + nth*(w+1),
                top: pos.top,
            }, disp);
        }
    }

    fn draw_row<'a>(&self, ascii: &[u8], pos: &UpperLeft, disp: &mut BitBuffer<'a>) -> Result<(), String> {
        let charset = self.charset();
        let indices = ascii.iter().map(|m| {
            let i = charset.into_iter().position(|c| *c == *m).unwrap_or_else(|| {
                panic!("missing char {m} in charset.");
            });
            i
        });
        let (w,_h) = self.dims();
        indices.enumerate().into_iter().for_each(|(i, v)| {
            let (left,top) = (pos.left+i*(w+1), pos.top);
            self.draw(v, &UpperLeft{left, top}, disp);
        });

        Ok(())
    }

}

pub struct FontSmall{}
impl Font for FontSmall {
    fn dims(&self) -> (usize, usize) { (8, 8) }
    fn charset(&self) -> &[u8] { SMALL_CHARSET }
    fn draw<'a>(&self, c: usize, pos: &UpperLeft, disp: &mut BitBuffer<'a>) {
        // eprintln!("Draw {c} @ {pos:?}");
        let (fw, fh) = self.dims();
        let out_row_stride = disp.width / 8;
        if c >= FONT_SM.len() {
            panic!("Invalid char for FontSmall: {c}");
        }
        let symbol = &FONT_SM[c];
        for y in 0 .. fh {
            let line = symbol[y];
            let out_y = pos.top + y;
            if pos.left + fw < disp.width && pos.left % 8 == 0{
                // fast path: copy full row
                disp.data[out_y * out_row_stride + pos.left/8] = symbol[y];
            } else {
                // slow path: copy any bits/pixels that fit, one-by-one
                assert!(fw <= 8 && fw > 0, "slow path code doesn't support >8 pixel widths yet.");

                let maxshift = fw-1;
                for x in 0 .. fw {
                    let out_x = pos.left + x;
                    let out_byte = out_x / 8;
                    let out_bit = 7 - (out_x % 8);

                    let in_bit = (1<<(maxshift-x)) & line;
                    let out_byte = &mut disp.data[out_y * out_row_stride + out_byte];
                    if in_bit > 0 {
                        *out_byte |= 1<<out_bit;
                    } else {
                        *out_byte &= !(1<<out_bit);
                    }
                }
            }
        }

    }
}
