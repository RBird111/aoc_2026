mod day_01;
mod day_02;

fn main() {
    let days: Vec<Box<dyn Day>> = vec![Box::new(day_01::Day1), Box::new(day_02::Day2)];
    days.into_iter().for_each(print_day);
}

pub trait Day {
    fn day_u32(&self) -> u32;
    fn part_1(&self) -> String;
    fn part_2(&self) -> String;
}

fn print_day<T: Day + ?Sized>(day: Box<T>) {
    println!("[DAY {}]:", day.day_u32());
    println!("\tPART 1: {}", day.part_1());
    println!("\tPART 2: {}\n", day.part_2());
}
