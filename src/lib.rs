use std::fmt;
use std::ops::Add;

enum TimeUnit {
    Seconds(u32),
    Minutes(u32),
    Hours(u32),
}

struct Clock {
    hour: u32,
    minute: u32,
    second: u32,
}

impl Clock {
    pub fn new(hour: u32, minute: u32, second: u32) -> Self {
        if hour > 23 {
            panic!("Hour must be less than 24, not {}", hour);
        }
        if minute > 59 {
            panic!("Minute must be less than 60, not {}", minute);
        }
        if second > 59 {
            panic!("Second must be less than 60, not {}", second);
        }
        Clock { hour, minute, second }
    }

    pub fn add(self, unit: TimeUnit) -> Self {
        match unit {
            TimeUnit::Seconds(s) => self.add_seconds(s),
            TimeUnit::Minutes(m) => self.add_minutes(m),
            TimeUnit::Hours(h) => self.add_hours(h),
        }
    }

    fn add_seconds(mut self, seconds: u32) -> Self {
        self.second += seconds;
        self.normalize();
        self
    }

    fn add_minutes(mut self, minutes: u32) -> Self {
        self.minute += minutes;
        self.normalize();
        self
    }

    fn add_hours(mut self, hours: u32) -> Self {
        self.hour += hours;
        self.normalize();
        self
    }

    fn normalize(&mut self) {
        self.minute += self.second / 60;
        self.second %= 60;
        self.hour += self.minute / 60;
        self.minute %= 60;
        self.hour %= 24;
    }
}

impl fmt::Display for Clock {
    fn fmt(&self, f: &mut fmt::Formatter) -> fmt::Result {
        write!(f, "{}:{}:{}", self.hour, self.minute, self.second)
    }
}

impl Add<TimeUnit> for Clock {
    type Output = Clock;
    fn add(self, unit: TimeUnit) -> Self::Output {
        self.add(unit)
    }
}

impl Add<u32> for Clock {
    type Output = Clock;
    fn add(self, minutes: u32) -> Self::Output {
        self.add(TimeUnit::Minutes(minutes))
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn new() {
        let clock = Clock::new(8, 40, 23);
        let clock_str = clock.to_string();
        assert_eq!(clock_str, "8:40:23");
    }

    #[test]
    fn adding() {
        let clock = Clock::new(8, 40, 23);
        let new_clock = clock + TimeUnit::Seconds(60);
        println!("clock is {}", clock.to_string());
        assert_eq!(new_clock.to_string(), "8:41:23");
        let new_clock = new_clock + TimeUnit::Minutes(60);
        assert_eq!(new_clock.to_string(), "9:41:23");
        let new_clock = new_clock + TimeUnit::Hours(21);
        assert_eq!(new_clock.to_string(), "6:41:23");
        let new_clock = new_clock + 2;
        assert_eq!(new_clock.to_string(), "6:43:23");
    }

    #[test]
    #[should_panic = "Hour must be less than 24, not 25"]
    fn hour_errors() {
        Clock::new(25, 61, 61);
    }

    #[test]
    #[should_panic = "Minute must be less than 60, not 61"]
    fn minute_errors() {
        Clock::new(23, 61, 61);
    }

    #[test]
    #[should_panic = "Second must be less than 60, not 61"]
    fn second_errors() {
        Clock::new(23, 20, 61);
    }
}
