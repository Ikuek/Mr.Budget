"""BE-04 category-assignment service — normalizes LLM guesses, rule correction, and user learning.

Normalizes the Vision LLM `category_guess` (free-form string) to one of the user's real category names.
1) User learning (which category the same raw_name was assigned to before) takes top priority
2) Keyword rules for correction
3) If still unknown, keep the guess as-is (with lowered confidence)
"""

from __future__ import annotations

# Keywords found in raw_name / guess -> category name
_KEYWORD_RULES: list[tuple[tuple[str, ...], str]] = [
    (("evoo", "chkn", "chicken", "spinach", "beef", "nuts", "produce", "grocery", "groceries", "milk", "egg", "bread"), "Groceries"),
    (("tissue", "towel", "lndry", "laundry", "bulb", "led", "household", "cleaner"), "Household"),
    (("hdmi", "cable", "battery", "aa ", "electronic", "usb", "charger"), "Electronics"),
    (("advil", "rx", "pharmacy", "medicine", "ibuprofen", "vitamin"), "Pharmacy"),
    (("coffee", "latte", "espresso", "starbucks"), "Coffee Shops"),
    (("restaurant", "dining", "lunch", "dinner", "cafe"), "Dining Out"),
    (("gas", "fuel", "oil change", "tire", "auto"), "Auto Maintenance"),
]


def normalize(
    raw_name: str,
    category_guess: str,
    base_confidence: float,
    *,
    known_categories: set[str],
    user_history: dict[str, str] | None = None,
) -> tuple[str, float]:
    """Returns (category_name, confidence). category_name is one of known_categories,
    or the guess fallback."""
    user_history = user_history or {}
    key = raw_name.strip().lower()

    # 1) User learning (definitive)
    if key in user_history and user_history[key] in known_categories:
        return user_history[key], 1.0

    # 2) If the LLM guess matches an existing category, use it
    if category_guess in known_categories:
        return category_guess, base_confidence

    # 3) Keyword-rule correction
    hay = f"{raw_name} {category_guess}".lower()
    for keywords, cat in _KEYWORD_RULES:
        if cat in known_categories and any(k in hay for k in keywords):
            # Rule correction nudges the confidence up slightly (floor 0.6)
            return cat, max(base_confidence, 0.6)

    # 4) Unknown: keep the guess as-is (but lower confidence to flag for review)
    return category_guess, min(base_confidence, 0.4)
