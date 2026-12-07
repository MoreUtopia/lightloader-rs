#[derive(Clone)]
pub enum MessageType {
    Log, Panic
}

#[macro_export]
macro_rules! print_log {
    ($type:expr, $($arg:tt)*) => {{
        use uefi::proto::console::text::Color;
        use core::fmt::Write;

        let message_type = $type;

        uefi::system::with_stdout(|stdout| {
            let color = match message_type {
                $crate::logger::MessageType::Log => Color::Blue,
                $crate::logger::MessageType::Panic => Color::Red,
            };

            let label = match message_type {
                $crate::logger::MessageType::Log => "log     ",
                $crate::logger::MessageType::Panic => "panic   ",
            };

            let _ = stdout.set_color(Color::LightGray, Color::Black);
            let _ = core::write!(stdout, "[lightloader] ");

            let _ = stdout.set_color(color, Color::Black);
            let _ = core::write!(stdout, "{} ", label);

            let _ = stdout.set_color(Color::White, Color::Black);
            let _ = core::writeln!(stdout, "| {}", format_args!($($arg)*));

            let _ = stdout.set_color(Color::LightGray, Color::Black);
        });
    }};
}
