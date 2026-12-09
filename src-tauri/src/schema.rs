// @generated-style diesel schema; keep in sync with migrations/.

diesel::table! {
    profiles (id) {
        id -> Integer,
        kind -> Text,
        name -> Text,
        sort_order -> Integer,
        value -> Nullable<Double>,
    }
}

diesel::table! {
    settings (key) {
        key -> Text,
        value -> Text,
    }
}

diesel::allow_tables_to_appear_in_same_query!(profiles, settings);
