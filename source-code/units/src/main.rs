use clap::Parser;
use uom::si::f64::{Length, Time, Velocity};
use uom::si::length::meter;
use uom::si::time::millisecond;
use uom::si::velocity::meter_per_second;

#[derive(Parser)]
struct Args {
    /// Starting position in meters.
    #[arg(long, default_value_t = 1.0, allow_negative_numbers = true)]
    x0_m: f64,

    /// Constant velocity in meters per second.
    #[arg(long, default_value_t = 2.0, allow_negative_numbers = true)]
    velocity_m_per_s: f64,

    /// Elapsed time in milliseconds.
    #[arg(long, default_value_t = 250.0)]
    elapsed_ms: f64,
}

fn main() {
    let args = Args::parse();

    // Deliberate bug for the demo: this formula expects elapsed time in seconds.
    let bad_position = args.x0_m + args.velocity_m_per_s * args.elapsed_ms;
    println!("Missing ms-to-s conversion: {bad_position:.2} m");

    let x0 = Length::new::<meter>(args.x0_m);
    let velocity = Velocity::new::<meter_per_second>(args.velocity_m_per_s);
    let dt = Time::new::<millisecond>(args.elapsed_ms);
    let displacement: Length = velocity * dt;
    let position = x0 + displacement;
    println!("Typed quantities: {:.2} m", position.get::<meter>());
}
