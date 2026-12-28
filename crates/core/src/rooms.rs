//! Room checklists ported from the beta.

pub const ROOMS: &[(&str, &[&str])] = &[
    ("Living room", &["Collect cups, dishes, and rubbish from visible surfaces.", "Put loose items that belong elsewhere into one basket.", "Fold blankets and straighten cushions.", "Clear and wipe one table or main surface.", "Return the basket items to their usual homes."]),
    ("Bedroom", &["Collect laundry from the floor and furniture.", "Put rubbish and empty packaging in the bin.", "Make the bed or straighten the bedding.", "Clear one bedside table or dresser surface.", "Put away the clothes you know where to store."]),
    ("Kitchen", &["Collect dishes and move them to the sink or dishwasher.", "Clear food packaging and rubbish.", "Put away ingredients and items with an obvious home.", "Wipe one counter section.", "Finish one batch of dishes."]),
    ("Bathroom", &["Collect used towels and laundry.", "Remove rubbish and empty packaging.", "Clear the sink and counter.", "Clean the mirror, sink, and faucet.", "Replace the hand towel and empty the bin."]),
    ("Office or desk area", &["Collect cups, rubbish, and unrelated items.", "Group papers into one temporary stack.", "Put everyday tools within easy reach.", "Clear one usable work surface.", "Sort the paper stack into action, keep, and recycle."]),
    ("Other room", &["Collect obvious rubbish.", "Group loose items by where they belong.", "Clear one visible surface.", "Put away a small batch of items.", "Choose one remaining area or stop for now."]),
];
