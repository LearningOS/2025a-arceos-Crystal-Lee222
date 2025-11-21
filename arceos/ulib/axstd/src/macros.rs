//! Standard library macros

/// Prints to the standard output.
///
/// Equivalent to the [`println!`] macro except that a newline is not printed at
/// the end of the message.
///
/// [`println!`]: crate::println
// #[macro_export]
// macro_rules! print {
//     ($($arg:tt)*) => {
//        $crate::io::__print_impl(format_args!($($arg)*));
//     }
// }

// /// Prints to the standard output, with a newline.
// #[macro_export]
// macro_rules! println {
//     () => { $crate::print!("\n") };
//     ($($arg:tt)*) => {
//         $crate::io::__print_impl(format_args!("{}\n", format_args!($($arg)*)));
//     }
// }

//exercise_1 change color
/// Prints to the standard output (with color).
#[macro_export]
macro_rules! print {
    ($($arg:tt)*) => {
        // 关键：调用底层 __print_impl，而非递归调用 print!
        // 注入红色ANSI转义序列：\x1B[31m（红色） + 内容 + \x1B[0m（重置颜色）
        $crate::io::__print_impl(format_args!("\x1B[31m{}\x1B[0m", format_args!($($arg)*)));
    }
}

/// Prints to the standard output with a newline (继承颜色).
#[macro_export]
macro_rules! println {
    () => { $crate::print!("\n") };  // 空行：调用带颜色的 print!
    ($($arg:tt)*) => {
        $crate::print!("{}\n", format_args!($($arg)*));  // 带内容：依赖 print! 的颜色逻辑
    }
}