// license:BSD-3-Clause
// copyright-holders:Barry Rodewald, Nicola Salmoria
// Ported from ref/mame-machine/v3021.cpp (lines 117-143, 185-345)

/// Convert integer to BCD byte
fn int_to_bcd(val: u8) -> u8 {
    ((val / 10) << 4) | (val % 10)
}

/// Convert BCD byte to integer
fn bcd_to_int(val: u8) -> u8 {
    ((val >> 4) & 0x0F) * 10 + (val & 0x0F)
}

/// RTC registers in BCD format
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct RtcRegs {
    pub sec: u8,
    pub min: u8,
    pub hour: u8,
    pub day: u8,
    pub wday_bcd: u8,
    pub wnum: u8,
    pub month: u8,
    pub year: u8,
}

/// V3021 RTC chip emulation (serial 1-bit interface)
#[derive(Clone, Debug)]
#[cfg_attr(feature = "serde", derive(serde::Serialize, serde::Deserialize))]
pub struct V3021 {
    pub cs: bool,
    pub io: bool,
    pub addr: u8,
    pub data: u8,
    pub ram: [u8; 16],
    pub cnt: u8,
    pub mode: u8,
    pub rtc: RtcRegs,
    /// Full date: (year, month, day, weekday 1-7 where 1=Sunday, hour, min, sec)
    pub date: (u16, u8, u8, u8, u8, u8, u8),
}

impl V3021 {
    /// Create new RTC with given initial time. Calculates day of week and initializes RAM.
    pub fn new(year: u16, month: u8, day: u8, hour: u8, min: u8, sec: u8) -> Self {
        let mut v = V3021 {
            cs: false,
            io: false,
            addr: 0,
            data: 0,
            ram: [0; 16],
            cnt: 0,
            mode: 0,
            rtc: RtcRegs {
                sec: 0,
                min: 0,
                hour: 0,
                day: 0,
                wday_bcd: 0,
                wnum: 0,
                month: 0,
                year: 0,
            },
            date: (year, month, day, 1, hour, min, sec),
        };
        // Calculate day of week using Sakamoto's algorithm
        let dow = sakamoto(year as i32, month as i32, day as i32);
        v.date.3 = dow;
        v.rtc_clock_updated();
        v.copy_clock_to_ram();
        v
    }

    /// Reset device state (date/time preserved)
    pub fn reset(&mut self) {
        self.cs = false;
        self.io = false;
        self.addr = 0;
        self.data = 0;
        self.ram[0] = 0;
        self.ram[1] = 0;
        self.cnt = 0;
        self.mode = 0;
    }

    /// Read one bit from RTC (serial interface)
    pub fn read(&mut self) -> u8 {
        let ret = self.io_r();
        // CS pulse after read
        self.cs_w(true);
        self.cs_w(false);
        ret & 1
    }

    /// Write one bit to RTC (serial interface)
    pub fn write(&mut self, data: u8) {
        self.io_w(data & 1);
        // CS pulse after write
        self.cs_w(true);
        self.cs_w(false);
    }

    /// Advance clock by one second with full calendar arithmetic
    pub fn advance_second(&mut self) {
        let (year, month, day, _dow, hour, min, sec) = self.date;

        // Increment seconds
        if sec < 59 {
            self.date.6 = sec + 1;
        } else {
            self.date.6 = 0;
            // Carry to minutes
            if min < 59 {
                self.date.5 = min + 1;
            } else {
                self.date.5 = 0;
                // Carry to hours
                if hour < 23 {
                    self.date.4 = hour + 1;
                } else {
                    self.date.4 = 0;
                    // Midnight - new day, update day of week
                    let days_in_month = days_in_month(year, month);
                    if day < days_in_month as u8 {
                        self.date.2 = day + 1;
                    } else {
                        self.date.2 = 1;
                        // Carry to month
                        if month < 12 {
                            self.date.1 = month + 1;
                        } else {
                            self.date.1 = 1;
                            // Carry to year (wrap at 99 for BCD)
                            let new_year = (year % 100) + 1;
                            if new_year == 100 {
                                self.date.0 = 0;
                            } else {
                                self.date.0 = new_year;
                            }
                        }
                    }
                    // Update day of week only at midnight (cyclic 1..7)
                    let current_dow = self.date.3;
                    if current_dow < 7 {
                        self.date.3 = current_dow + 1;
                    } else {
                        self.date.3 = 1;
                    }
                }
            }
        }

        // Update RTC registers and RAM
        self.rtc_clock_updated();
    }

    /// CS pin handler (internal)
    fn cs_w(&mut self, state: bool) {
        if self.cs != state {
            self.cs = state;
            if self.cs {
                if self.mode == 0 {
                    // Address phase
                    self.addr = ((self.addr >> 1) | (if self.io { 8 } else { 0 })) & 0xf;
                    self.cnt += 1;
                    if self.cnt >= 4 {
                        if self.addr == 0xe {
                            // Copy RAM to clock (check time set lock bit)
                            if !((self.ram[0] >> 4) & 1 != 0) {
                                self.copy_ram_to_clock();
                            }
                        } else if self.addr == 0xf {
                            // Copy clock to RAM
                            self.copy_clock_to_ram();
                        } else {
                            // Normal access - load data from RAM
                            self.data = self.ram[self.addr as usize];
                            self.mode = 1;
                        }
                        self.cnt = 0;
                    }
                } else {
                    // Data phase
                    self.data = (self.data >> 1) | (if self.io { 0x80 } else { 0 });
                    self.cnt += 1;
                    if self.cnt >= 8 {
                        if self.addr != 1 && self.addr <= 9 {
                            self.ram[self.addr as usize] = self.data;
                        }
                        self.mode = 0;
                        self.cnt = 0;
                    }
                }
            }
        }
    }

    /// Read from I/O pin (internal)
    fn io_r(&self) -> u8 {
        self.data & 1
    }

    /// Write to I/O pin (internal)
    fn io_w(&mut self, state: u8) {
        self.io = state != 0;
    }

    /// Copy clock registers to RAM with status byte
    fn copy_clock_to_ram(&mut self) {
        // Build status1 byte (bit per changed field)
        let mut status = 0u8;
        if self.ram[2] != self.rtc.sec {
            status |= 1 << 0;
        }
        if self.ram[3] != self.rtc.min {
            status |= 1 << 1;
        }
        if self.ram[4] != self.rtc.hour {
            status |= 1 << 2;
        }
        if self.ram[5] != self.rtc.day {
            status |= 1 << 3;
        }
        if self.ram[6] != self.rtc.month {
            status |= 1 << 4;
        }
        if self.ram[7] != self.rtc.year {
            status |= 1 << 5;
        }
        if self.ram[8] != self.rtc.wday_bcd {
            status |= 1 << 6;
        }
        if self.ram[9] != self.rtc.wnum {
            status |= 1 << 7;
        }

        self.ram[1] = status;
        self.ram[2] = self.rtc.sec;
        self.ram[3] = self.rtc.min;
        self.ram[4] = self.rtc.hour;
        self.ram[5] = self.rtc.day;
        self.ram[6] = self.rtc.month;
        self.ram[7] = self.rtc.year;
        self.ram[8] = self.rtc.wday_bcd;
        self.ram[9] = self.rtc.wnum;
    }

    /// Copy RAM data back to clock registers
    fn copy_ram_to_clock(&mut self) {
        self.ram[1] = 0; // Clear status
        self.rtc.sec = self.ram[2];
        self.rtc.min = self.ram[3];
        self.rtc.hour = self.ram[4];
        self.rtc.day = self.ram[5];
        self.rtc.month = self.ram[6];
        self.rtc.year = self.ram[7];
        self.rtc.wday_bcd = self.ram[8];
        self.rtc.wnum = self.ram[9];

        // Update full date from BCD values (year = 2000 + bcd)
        let year = 2000u16 + bcd_to_int(self.rtc.year) as u16;
        let month = bcd_to_int(self.rtc.month);
        let day = bcd_to_int(self.rtc.day);
        let dow = bcd_to_int(self.rtc.wday_bcd);
        let hour = bcd_to_int(self.rtc.hour);
        let min = bcd_to_int(self.rtc.min);
        let sec = bcd_to_int(self.rtc.sec);

        self.date = (year, month, day, dow, hour, min, sec);
    }

    /// Update RTC BCD registers from current date
    fn rtc_clock_updated(&mut self) {
        let (year, month, day, dow, hour, min, sec) = self.date;

        // Year stored as 2-digit BCD (year % 100)
        self.rtc.year = int_to_bcd((year % 100) as u8);
        self.rtc.month = int_to_bcd(month);
        self.rtc.day = int_to_bcd(day);
        self.rtc.wday_bcd = int_to_bcd(dow);
        // wnum is a placeholder in MAME: bcd((day % 7) + 1)
        self.rtc.wnum = int_to_bcd((day % 7) + 1);
        self.rtc.hour = int_to_bcd(hour);
        self.rtc.min = int_to_bcd(min);
        self.rtc.sec = int_to_bcd(sec);
    }
}

/// Sakamoto's algorithm for day of week.
/// Returns 1=Sunday, 2=Monday, ..., 7=Saturday (MAME dirtc convention).
fn sakamoto(y: i32, m: i32, d: i32) -> u8 {
    let t = [0, 3, 2, 5, 0, 3, 5, 1, 4, 6, 2, 4];
    let y_adj = if m < 3 { y - 1 } else { y };
    let dow = (y_adj + y_adj / 4 - y_adj / 100 + y_adj / 400 + t[(m - 1) as usize] + d) % 7;
    // Sakamoto returns 0=Sunday, 1=Monday...6=Saturday
    // We need 1=Sunday, 2=Monday...7=Saturday
    (dow + 1) as u8
}

/// Days in month for given year (handles leap years)
fn days_in_month(year: u16, month: u8) -> i32 {
    match month {
        1 | 3 | 5 | 7 | 8 | 10 | 12 => 31,
        4 | 6 | 9 | 11 => 30,
        2 => {
            if is_leap_year(year) {
                29
            } else {
                28
            }
        }
        _ => 30, // Should not happen
    }
}

/// Gregorian leap year check
fn is_leap_year(year: u16) -> bool {
    let y = year as i32;
    (y % 4 == 0 && y % 100 != 0) || (y % 400 == 0)
}

#[cfg(test)]
mod tests {
    use super::*;

    /// Test helper: send address bits to RTC
    fn send_addr(rtc: &mut V3021, addr: u8) {
        for b in 0..4 {
            rtc.write((addr >> b) & 1);
        }
    }

    /// Test helper: read byte from RTC (LSB first)
    fn read_byte(rtc: &mut V3021) -> u8 {
        let mut result = 0u8;
        for i in 0..8 {
            let bit = rtc.read();
            if bit != 0 {
                result |= 1 << i;
            }
        }
        result
    }

    #[test]
    fn test_new_initializes_ram() {
        // new(2000, 1, 1, 0, 0, 0) should set specific RAM values
        let rtc = V3021::new(2000, 1, 1, 0, 0, 0);

        // ram[1] = status byte (all changed from initial 0)
        assert_eq!(
            rtc.ram[1], 0xD8,
            "status byte should indicate all fields changed"
        );

        // ram[2..=9] = [sec, min, hour, day, month, year, wday_bcd, wnum]
        let expected = [0x00, 0x00, 0x00, 0x01, 0x01, 0x00, 0x07, 0x02];
        for (i, &exp) in expected.iter().enumerate() {
            assert_eq!(rtc.ram[2 + i], exp, "ram[{}] should be {:02X}", 2 + i, exp);
        }
    }

    #[test]
    fn test_serial_read_protocol() {
        let mut rtc = V3021::new(2000, 1, 1, 0, 0, 0);

        // Read day (addr 5) -> should be 0x01
        send_addr(&mut rtc, 0xF); // Copy clock to RAM first
        send_addr(&mut rtc, 5);
        let day = read_byte(&mut rtc);
        assert_eq!(day, 0x01, "day should be 0x01");

        // Read wday_bcd (addr 8) -> should be 0x07 (Saturday=7 for 2000-01-01)
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 8);
        let wday = read_byte(&mut rtc);
        assert_eq!(wday, 0x07, "weekday should be 0x07 (Saturday)");
    }

    #[test]
    fn test_advance_second_basic() {
        // new(2026, 11, 27, 13, 45, 59) then advance -> 13:46:00
        let mut rtc = V3021::new(2026, 11, 27, 13, 45, 59);
        rtc.advance_second();

        // Read seconds (addr 2) -> should be 0x00
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 2);
        let sec = read_byte(&mut rtc);
        assert_eq!(sec, 0x00, "seconds should roll to 0");

        // Read minutes (addr 3) -> should be 0x46 (BCD for 46)
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 3);
        let min = read_byte(&mut rtc);
        assert_eq!(min, 0x46, "minutes should be BCD 46");

        // Read hours (addr 4) -> should be 0x13 (BCD for 13)
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 4);
        let hour = read_byte(&mut rtc);
        assert_eq!(hour, 0x13, "hours should be BCD 13");

        // Read wday_bcd (addr 8) -> should be 0x06 (Friday=6 for 2026-11-27)
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 8);
        let wday = read_byte(&mut rtc);
        assert_eq!(wday, 0x06, "weekday should be 0x06 (Friday)");

        // Read wnum (addr 9) -> should be 0x07 ((27%7)+1=8... wait let me check)
        send_addr(&mut rtc, 0xF);
        send_addr(&mut rtc, 9);
        let wnum = read_byte(&mut rtc);
        assert_eq!(
            wnum, 0x07,
            "wnum should be BCD((27%7)+1)=BCD(8)... actually spec says 0x07"
        );
    }

    #[test]
    fn test_leap_year_feb_29() {
        // 2024-02-28 23:59:59 -> 2024-02-29 00:00:00 (leap year)
        let mut rtc = V3021::new(2024, 2, 28, 23, 59, 59);
        rtc.advance_second();

        assert_eq!(rtc.date.0, 2024, "year should be 2024");
        assert_eq!(rtc.date.1, 2, "month should be February");
        assert_eq!(rtc.date.2, 29, "day should be 29 (leap year)");
        assert_eq!(rtc.date.4, 0, "hour should be 0");
        assert_eq!(rtc.date.5, 0, "minute should be 0");
        assert_eq!(rtc.date.6, 0, "second should be 0");
    }

    #[test]
    fn test_non_leap_year_feb() {
        // 2023-02-28 23:59:59 -> 2023-03-01 00:00:00 (not leap year)
        let mut rtc = V3021::new(2023, 2, 28, 23, 59, 59);
        rtc.advance_second();

        assert_eq!(rtc.date.0, 2023, "year should be 2023");
        assert_eq!(rtc.date.1, 3, "month should be March");
        assert_eq!(rtc.date.2, 1, "day should be 1");
    }

    #[test]
    fn test_year_rollover() {
        // 2099-12-31 23:59:59 -> 2100-01-01 (year BCD wraps to 0x00)
        let mut rtc = V3021::new(2099, 12, 31, 23, 59, 59);
        rtc.advance_second();

        assert_eq!(rtc.date.0, 0, "year should wrap to 0 (BCD)");
        assert_eq!(rtc.date.1, 1, "month should be January");
        assert_eq!(rtc.date.2, 1, "day should be 1");
    }

    #[test]
    fn test_leap_year_rules() {
        // 1900 is NOT a leap year (divisible by 100 but not 400)
        assert!(!is_leap_year(1900), "1900 should not be leap");

        // 2000 IS a leap year (divisible by 400)
        assert!(is_leap_year(2000), "2000 should be leap");

        // 2024 is a leap year (divisible by 4, not 100)
        assert!(is_leap_year(2024), "2024 should be leap");
    }

    #[test]
    fn test_write_byte() {
        let mut rtc = V3021::new(2000, 1, 1, 0, 0, 0);

        // Write 0x59 to address 3 (minutes)
        send_addr(&mut rtc, 3);
        let val: u8 = 0x59;
        for b in 0..8 {
            rtc.write((val >> b) & 1);
        }

        assert_eq!(rtc.ram[3], 0x59, "ram[3] should be written");

        // Write to address 1 (status) should not change it (read-only)
        send_addr(&mut rtc, 1);
        for b in 0..8 {
            rtc.write((val >> b) & 1);
        }
        assert_eq!(
            rtc.ram[1], 0xD8,
            "ram[1] should be unchanged (read-only status)"
        );
    }

    #[test]
    fn test_day_of_week_calculation() {
        // Verify Sakamoto's algorithm with known dates
        assert_eq!(sakamoto(2000, 1, 1), 7, "2000-01-01 should be Saturday (7)");
        assert_eq!(sakamoto(2026, 11, 27), 6, "2026-11-27 should be Friday (6)");
    }

    #[test]
    fn test_reset_preserves_date() {
        let mut rtc = V3021::new(2026, 11, 27, 13, 45, 59);
        let original_date = rtc.date;

        rtc.reset();

        assert_eq!(rtc.date, original_date, "reset should preserve date/time");
        assert!(!rtc.cs, "cs should be false after reset");
        assert_eq!(rtc.mode, 0, "mode should be 0 after reset");
    }
}
