use std::collections::HashMap;

pub fn init_map() -> HashMap<&'static str, (&'static str, i32)> {
    HashMap::from([
        // https://t.me/addstickers/KoboldPointa
        ("AgADYyQAAik2iVA", ("Kobold", 1)),
        ("AgADfR4AAhh7iVA", ("Kobold", 10)),
        ("AgADhx4AAp0LkFA", ("Kobold", 50)),
        ("AgADCyAAAiMEkVA", ("Kobold", 100)),
        ("AgADSCMAAonGkVA", ("Kobold", -1)),
        ("AgADCSEAA_KJUA", ("Kobold", -10)),
        ("AgADjyQAAuAqiFA", ("Kobold", -50)),
        ("AgADqR4AAp8siFA", ("Kobold", -100)),
        // https://t.me/addstickers/RatPointa
        ("AgADAiMAAgqSgFA", ("Rat", 1)),
        ("AgADCCIAAjongVA", ("Rat", 10)),
        ("AgADjx8AArRbgFA", ("Rat", 50)),
        ("AgAD5iIAAoshgFA", ("Rat", 100)),
        ("AgADRCcAApydgVA", ("Rat", -1)),
        ("AgADoyEAAuIBgVA", ("Rat", -10)),
        ("AgADhB4AAp3OgFA", ("Rat", -50)),
        ("AgADHiEAAutwgVA", ("Rat", -100)),
    ])
}
