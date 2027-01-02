//! Would the line earn money? Costs for each car, for each car a day of capacity and for the site, against sales.
//! All of it supposes that the machine works, which nobody has shown.

use crate::{body::CAR, gaps::DAILY, mill::DAY, programme::Design, units::YEAR};

/// Where a figure comes from.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Basis {
    /// From our own model of the factory.
    Calculated,
    /// From statistics or a price list.
    Published,
    /// Nobody can quote it yet.
    Guess,
}

/// A figure at its best, as expected and at its worst.
#[derive(Clone, Copy, Debug)]
pub struct Figure {
    /// Best for us first.
    pub range: [f64; 3],
    /// Where it comes from.
    pub basis: Basis,
}

const fn guess(best: f64, likely: f64, worst: f64) -> Figure {
    Figure { range: [best, likely, worst], basis: Basis::Guess }
}
const fn published(value: f64) -> Figure {
    Figure { range: [value; 3], basis: Basis::Published }
}

/// What a buyer pays for a new car in the US, dollars. Kelley Blue Book, November 2026,
/// https://www.goodcarbadcar.net/new-car-prices-november-2026-atp-flat-51091-inventory-fed-hike/
pub const STICKER: Figure = published(51_091.0);
/// What the dealer keeps of it. Haig Report, second quarter of 2026,
/// https://theshopmag.com/haig-partners-q2-2026-report-dealership-ma-franchise-horsepower-index/
pub const DEALER: Figure = published(2_764.0);
/// Motors, battery, chips, tyres, glass and seats for one car, bought. Nobody has a recipe for them in the mills.
pub const BOUGHT: Figure = guess(5e3, 10e3, 15e3);
/// Share of sales for repairs under warranty.
/// https://www.wardsauto.com/news/the-100b-quality-tax-why-the-industry-is-losing-the-war-on-defects/817897/
pub const WARRANTY: Figure = Figure { range: [0.03, 0.035, 0.04], basis: Basis::Published };
/// Share of sales for selling, shipping and the office.
pub const SELLING: Figure = guess(0.03, 0.05, 0.08);

/// Vessels, doors, pumps and plates for one car a day, dollars.
const VESSELS: f64 = 13.55e6;
/// Surfaces that catch stray gas, for one car a day, m².
pub const PANELS: f64 = 910_448.0;
/// A square metre of them, dollars.
pub const PANEL: Figure = guess(10.0, 100.0, 1_000.0);
/// Hall, cooling, power supply and ordinary machines, dollars.
pub const HALL: Figure = guess(10e6, 20e6, 40e6);
/// People on the payroll, around the clock.
pub const CREW: Figure = guess(40.0, 60.0, 100.0);
/// What an hour of work in manufacturing costs the employer, dollars. BLS, September 2026,
/// https://www.bls.gov/news.release/ecec.t04.htm
pub const HOUR: Figure = published(48.92);
const HOURS: f64 = 2_080.0;
/// Interest and wear, as a share of the price of the equipment each year.
pub const CAPITAL: Figure = guess(0.15, 0.15, 0.15);
/// Repairs and insurance, the same way.
pub const UPKEEP: Figure = guess(0.04, 0.04, 0.04);

/// Industrial diamond powder in dollars per kilogram: recovered from old tools, and imported.
/// 15 million carats for $540,000, and 21 cents a carat, in 2025. https://pubs.usgs.gov/periodicals/mcs2026/mcs2026-diamond.pdf
pub const POWDER: [f64; 2] = [0.036 / CARAT, 0.21 / CARAT];
/// Made in the world in a year, kg: 15 billion carats (same source).
pub const WORLD: f64 = 15e9 * CARAT;
const CARAT: f64 = 2e-4;

/// How things turn out.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Case {
    /// Every guess falls our way.
    Best,
    /// What we expect.
    Likely,
    /// Every guess falls against us.
    Worst,
}

impl Figure {
    /// The figure in this case.
    pub const fn at(&self, case: Case) -> f64 {
        self.range[case as usize]
    }
}

/// What is sold.
#[derive(Clone, Copy, Debug)]
pub struct Product {
    /// What the factory gets for one, dollars.
    pub price: f64,
    /// Grown diamond in one, kg.
    pub mass: f64,
    /// Parts that are bought for one, dollars.
    pub bought: f64,
    /// Share of the price for warranty, selling, shipping and the office.
    pub share: f64,
}

impl Product {
    /// The car of the film, at the price of an average new car.
    pub const fn car(case: Case) -> Self {
        Self {
            price: STICKER.at(case) - DEALER.at(case),
            mass: CAR,
            bought: BOUGHT.at(case),
            share: WARRANTY.at(case) + SELLING.at(case),
        }
    }
    /// A kilogram of diamond.
    pub const fn diamond(price: f64, case: Case) -> Self {
        Self { price, mass: 1.0, bought: 0.0, share: SELLING.at(case) }
    }
    /// Acetylene and electricity for one, with the rejects, dollars.
    pub fn running(&self) -> [f64; 2] {
        Design::proposed().running(self.mass).map(|sum| sum / (1.0 - DAILY.scrap))
    }
    /// What one leaves for equipment, people and profit, dollars.
    pub fn margin(&self) -> f64 {
        self.price * (1.0 - self.share) - self.bought - self.running().iter().sum::<f64>()
    }
    /// Yearly cost of the vacuum equipment that one a year needs, dollars. It grows with the output.
    pub fn vacuum(&self, case: Case) -> f64 {
        vacuum(case) * (CAPITAL.at(case) + UPKEEP.at(case)) * self.mass / CAR * DAY / YEAR
    }
    /// Profit of a year in which so many are sold, before tax and before paying back the development, dollars.
    pub fn profit(&self, yearly: f64, case: Case) -> f64 {
        yearly * (self.margin() - self.vacuum(case)) - site(case).iter().sum::<f64>()
    }
    /// How many a year pay for the site. None if each one loses money, so that no number is enough.
    pub fn break_even(&self, case: Case) -> Option<f64> {
        let each = self.margin() - self.vacuum(case);
        (each > 0.0).then(|| site(case).iter().sum::<f64>() / each)
    }
    /// Lowest price at which so many a year pay for everything, dollars.
    pub fn lowest_price(&self, yearly: f64, case: Case) -> f64 {
        self.price - self.profit(yearly, case) / yearly / (1.0 - self.share)
    }
    /// The most that vacuum equipment for one car a day may cost in the largest of factories, dollars.
    pub fn vacuum_limit(&self, case: Case) -> f64 {
        vacuum(case) * self.margin() / self.vacuum(case)
    }
}

/// Price of the vacuum equipment for one car a day, dollars.
pub const fn vacuum(case: Case) -> f64 {
    VESSELS + PANELS * PANEL.at(case)
}

/// Yearly cost of hall and crew, whatever is made, dollars.
pub const fn site(case: Case) -> [f64; 2] {
    [HALL.at(case) * (CAPITAL.at(case) + UPKEEP.at(case)), CREW.at(case) * HOURS * HOUR.at(case)]
}

#[cfg(test)]
mod tests {
    use super::*;

    const CARS: f64 = YEAR / DAY;

    #[test]
    fn profit_is_sales_minus_every_cost() {
        let (case, car) = (Case::Likely, Product::car(Case::Likely));
        let equipment = vacuum(case) + HALL.at(case);
        let costs = CARS * (car.bought + car.share * car.price + car.running().iter().sum::<f64>())
            + equipment * (CAPITAL.at(case) + UPKEEP.at(case))
            + CREW.at(case) * HOURS * HOUR.at(case);
        assert!((car.profit(CARS, case) - (CARS * car.price - costs)).abs() < 1.0);
    }

    #[test]
    fn a_car_a_day_loses_money_as_planned_and_more_cars_do_not_help() {
        let car = Product::car(Case::Likely);
        assert!(car.margin() > 0.0);
        assert!(car.profit(CARS, Case::Likely) < 0.0);
        assert_eq!(car.break_even(Case::Likely), None);
        assert!(car.vacuum_limit(Case::Likely) < vacuum(Case::Likely));
    }

    #[test]
    fn selling_the_break_even_number_earns_nothing() {
        let powder = Product::diamond(POWDER[0], Case::Likely);
        let enough = powder.break_even(Case::Likely).unwrap();
        assert!(powder.profit(enough, Case::Likely).abs() < 1.0);
        let price = powder.lowest_price(1e5, Case::Likely);
        assert!(Product::diamond(price, Case::Likely).profit(1e5, Case::Likely).abs() < 1.0);
    }

    #[test]
    fn whether_diamond_earns_money_hangs_on_the_guessed_vacuum_price() {
        let yearly = CAR * CARS;
        let profit = |price, case| Product::diamond(price, case).profit(yearly, case);
        assert!(profit(POWDER[0], Case::Likely) > 0.0);
        assert!(profit(POWDER[0], Case::Worst) < 0.0);
        assert!(profit(POWDER[1], Case::Worst) > 0.0);
    }
}
