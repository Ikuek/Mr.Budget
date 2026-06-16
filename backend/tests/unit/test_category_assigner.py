"""Unit tests for BE-04 category assignment."""

from __future__ import annotations

from app.services.category_assigner import normalize

KNOWN = {"Groceries", "Household", "Electronics", "Pharmacy", "Coffee Shops"}


def test_guess_matching_known_category_is_kept():
    cat, conf = normalize("ROTISSERIE CHKN", "Groceries", 0.99, known_categories=KNOWN)
    assert cat == "Groceries"
    assert conf == 0.99


def test_keyword_rule_corrects_unknown_guess():
    # The guess is not an existing category -> corrected by keyword rules
    cat, conf = normalize("HDMI CABLE 2PK", "Cables", 0.4, known_categories=KNOWN)
    assert cat == "Electronics"
    assert conf >= 0.6


def test_user_history_takes_priority():
    history = {"costco hotdog": "Dining Out"}
    cat, conf = normalize(
        "Costco Hotdog", "Groceries", 0.9, known_categories=KNOWN | {"Dining Out"}, user_history=history
    )
    assert cat == "Dining Out"
    assert conf == 1.0


def test_unknown_falls_back_low_confidence():
    cat, conf = normalize("MYSTERY ITEM", "Unknownia", 0.8, known_categories=KNOWN)
    assert cat == "Unknownia"
    assert conf <= 0.4
