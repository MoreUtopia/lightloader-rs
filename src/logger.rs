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
            let (color, label) = match message_type {
                $crate::logger::MessageType::Log   => (Color::Blue, "log      "),
                $crate::logger::MessageType::Panic => (Color::Red,  "panic    "),
            };

            let _ = (|| -> Option<()> {
                stdout.set_color(Color::LightGray, Color::Black).ok()?;
                core::write!(stdout, "[lightloader] ").ok()?;
            
                stdout.set_color(color, Color::Black).ok()?;
                core::write!(stdout, "{} ", label).ok()?;
            
                stdout.set_color(Color::White, Color::Black).ok()?;
                core::writeln!(stdout, "| {}", format_args!($($arg)*)).ok()?;
            
                stdout.set_color(Color::LightGray, Color::Black).ok()?;
                Some(())
            })();
        });
    }};
}
