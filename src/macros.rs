#[macro_export]
macro_rules! use_context {
    ($use_function_name:ident, $struct_name:ident, { $( $field_name:ident : $field_type:ty ),* }) => {
        #[derive(Clone, Copy)]
        pub struct $struct_name {
            $( $field_name: $field_type, )*
        }

        pub fn $use_function_name() -> $struct_name {
            use_hook(|| $struct_name {
                $( $field_name: consume_context(), )*
            })
        }
    };
}

#[macro_export]
macro_rules! add_context {
    ($($context_value:expr),+ $(,)?) => {
        pub fn context_init() {
            $(
                provide_context(use_signal(|| $context_value));
            )+
        }
    };
}

#[macro_export]
macro_rules! context_init {
    ($($module:ident),*) => {
        $(
            $module::context_init();
        )*
    };
}
