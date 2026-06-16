"""Password hashing + token generation (standard library only).

PBKDF2-HMAC-SHA256 is used so there is no native/compiled dependency. For a
production system prefer bcrypt/argon2 and httpOnly cookies; this is a solid,
portable baseline for local/self-hosted use.
"""

from __future__ import annotations

import base64
import hashlib
import hmac
import secrets

_ALGO = "pbkdf2_sha256"
_ITERATIONS = 200_000


def hash_password(password: str) -> str:
    salt = secrets.token_bytes(16)
    dk = hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), salt, _ITERATIONS)
    return f"{_ALGO}${_ITERATIONS}${_b64(salt)}${_b64(dk)}"


def verify_password(password: str, stored: str) -> bool:
    try:
        algo, iters, salt_b64, dk_b64 = stored.split("$")
        if algo != _ALGO:
            return False
        salt = _unb64(salt_b64)
        expected = _unb64(dk_b64)
        actual = hashlib.pbkdf2_hmac("sha256", password.encode("utf-8"), salt, int(iters))
        return hmac.compare_digest(actual, expected)
    except Exception:  # noqa: BLE001
        return False


def new_token() -> str:
    return secrets.token_urlsafe(32)


def new_invite_code() -> str:
    # Short, shareable, unambiguous-ish.
    return secrets.token_urlsafe(6)


def _b64(b: bytes) -> str:
    return base64.urlsafe_b64encode(b).decode("ascii")


def _unb64(s: str) -> bytes:
    return base64.urlsafe_b64decode(s.encode("ascii"))
