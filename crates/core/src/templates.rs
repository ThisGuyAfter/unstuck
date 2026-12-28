//! Ported from the beta's `templates` table.

pub struct Template {
    pub name: &'static str,
    /// Alternatives; each is a list of fragments that must appear in order.
    pub matches: &'static [&'static [&'static str]],
    pub steps: &'static [(&'static str, u32)],
}

pub const TEMPLATES: &[Template] = &[
    Template {
        name: "closet",
        matches: &[&["closet"], &["wardrobe"], &["clothes"], &["clothing"]],
        steps: &[
            ("Choose one section of the closet to work on (one shelf, one rail, or the floor).", 3),
            ("Get a laundry basket and one empty bag or box for items that do not belong here.", 3),
            ("Take everything from that one section and make a small visible sorting area.", 5),
            ("Group items into keep here, laundry, elsewhere, and unsure.", 8),
            ("Put the keep items back by type, hanging or folding only what fits in this section.", 8),
            ("Move the laundry and elsewhere piles to their next destination.", 5),
            ("Stop here or choose the next closet section.", 2),
        ],
    },
    Template {
        name: "photos",
        matches: &[&["photo app"], &["photos app"], &["camera roll"], &["photo library"], &["organize photos"], &["clean", "photos"], &["delete", "photos"]],
        steps: &[
            ("Open your Photos app and go to the library or Albums view.", 2),
            ("Start with one easy category, such as screenshots or duplicates. Do not sort the whole library.", 3),
            ("Review a small batch and select only obvious unwanted images.", 5),
            ("Delete that batch, then check that anything important is still there.", 2),
            ("Review large videos separately if freeing storage is the goal.", 5),
            ("Check Recently Deleted before permanently removing anything.", 2),
        ],
    },
    Template {
        name: "living room",
        matches: &[&["living room"], &["lounge"], &["family room"]],
        steps: &[
            ("Bring a small trash bag into the living room.", 1),
            ("Collect visible cups, dishes, wrappers, and rubbish. Leave other items for now.", 5),
            ("Put loose items that belong elsewhere into one carry basket.", 5),
            ("Fold blankets and straighten the cushions.", 3),
            ("Clear one surface, such as the coffee table. Return only the items that belong there.", 5),
            ("Take the basket to its destination and put away what you can.", 5),
            ("Take an after photo or stop. The room does not need to be perfect.", 2),
        ],
    },
    Template {
        name: "kitchen",
        matches: &[&["kitchen"], &["dishes"], &["countertop"]],
        steps: &[
            ("Choose one zone: sink, counter, or table. Start with only that zone.", 2),
            ("Throw away visible food packaging and rubbish.", 3),
            ("Gather cups, plates, and utensils and move them to the sink or dishwasher.", 4),
            ("Load or wash one manageable batch of dishes.", 8),
            ("Wipe the cleared section of counter.", 3),
            ("Put away the items that have an obvious home.", 5),
            ("Pause and decide whether another zone is worth doing now.", 1),
        ],
    },
    Template {
        name: "laundry",
        matches: &[&["laundry"], &["wash clothes"], &["fold clothes"]],
        steps: &[
            ("Gather the clothes you want to wash into one basket.", 4),
            ("Separate only what needs a different wash (for example, towels or delicates).", 3),
            ("Put one load into the washer without overfilling it.", 3),
            ("Add detergent and choose the usual cycle for that load.", 2),
            ("Start the washer and set a reminder for when it should finish.", 1),
            ("When it is done, move the load to the dryer or drying rack.", 4),
            ("Set a small finish line: fold five items or put away one category.", 5),
        ],
    },
    Template {
        name: "desk",
        matches: &[&["desk"], &["workspace"], &["workspace"], &["work space"]],
        steps: &[
            ("Choose the desktop only. Ignore drawers and cables for this round.", 2),
            ("Remove rubbish, cups, and dishes.", 3),
            ("Put papers into one stack without sorting them yet.", 3),
            ("Return items you use every day to the easiest-to-reach spots.", 5),
            ("Wipe the cleared work surface.", 3),
            ("Sort the paper stack into action, keep, and recycle piles.", 6),
        ],
    },
    Template {
        name: "paperwork",
        matches: &[&["mail"], &["paperwork"], &["bills"], &["documents"], &["forms"]],
        steps: &[
            ("Gather the papers into one pile and bring a pen and a place to sort them.", 3),
            ("Separate anything with a deadline or payment notice.", 4),
            ("Open or read only the first urgent item.", 5),
            ("Write down the next physical action for that item (pay, reply, sign, or call).", 3),
            ("Complete one action or set a specific reminder for it.", 5),
            ("Put the remaining papers into a single temporary folder.", 3),
        ],
    },
    Template {
        name: "packing",
        matches: &[&["pack"], &["suitcase"], &["trip"], &["travel"]],
        steps: &[
            ("Check the destination, weather, and length of the trip.", 4),
            ("Put out a bag or suitcase and make space to pack.", 2),
            ("Gather clothes for each day plus one spare outfit.", 8),
            ("Add toiletries, chargers, medication, and essential personal items.", 6),
            ("Check travel documents, keys, wallet, and any tickets.", 4),
            ("Do one final check against your list and close the bag.", 3),
        ],
    },
    Template {
        name: "bathroom",
        matches: &[&["clean", "bathroom"], &["bathroom"]],
        steps: &[
            ("Put cleaning supplies and a rubbish bag within reach.", 2),
            ("Clear rubbish and used towels from the room.", 3),
            ("Apply the appropriate cleaner to the sink and counter, following its label.", 2),
            ("Clean the mirror and sink.", 5),
            ("Clean the toilet with its appropriate cleaner.", 5),
            ("Replace the hand towel and empty the rubbish.", 3),
            ("Finish by clearing one remaining visible surface.", 3),
        ],
    },
    Template {
        name: "email",
        matches: &[&["email"], &["inbox"], &["reply to"], &["message"]],
        steps: &[
            ("Open the email or message app and choose one conversation only.", 2),
            ("Read the message and identify what response it needs.", 3),
            ("Write a rough reply without polishing it.", 5),
            ("Check names, dates, and any promised details.", 2),
            ("Send it, or save a draft with a reminder to return.", 1),
        ],
    },
];
