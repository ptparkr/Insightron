import os
import sys
import tomllib
import logging
from pathlib import Path
from typing import Any, Optional
from functools import cache

logger = logging.getLogger(__name__)


def get_user_config_dir() -> Path:
    """Return platform-specific standard user configuration directory."""
    if sys.platform == "win32":
        base = os.environ.get("APPDATA")
        if base:
            return Path(base) / "Insightron"
        return Path.home() / "AppData" / "Roaming" / "Insightron"
    elif sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support" / "Insightron"
    else:
        base = os.environ.get("XDG_CONFIG_HOME")
        if base:
            return Path(base) / "insightron"
        return Path.home() / ".config" / "insightron"


def get_user_data_dir() -> Path:
    """Return platform-specific standard user data directory."""
    if sys.platform == "win32":
        base = os.environ.get("LOCALAPPDATA")
        if base:
            return Path(base) / "Insightron"
        return Path.home() / "AppData" / "Local" / "Insightron"
    elif sys.platform == "darwin":
        return Path.home() / "Library" / "Application Support" / "Insightron"
    else:
        base = os.environ.get("XDG_DATA_HOME")
        if base:
            return Path(base) / "insightron"
        return Path.home() / ".local" / "share" / "insightron"


def find_config_file() -> Optional[Path]:
    """
    Search for configuration file in priority order:
    1. INSIGHTRON_CONFIG environment variable
    2. Current working directory config.toml
    3. User configuration directory (~/.config/insightron/config.toml or %APPDATA%/Insightron/config.toml)
    4. Project root config.toml (if running from source checkout)
    5. Bundled default config inside the package
    """
    env_cfg = os.environ.get("INSIGHTRON_CONFIG")
    if env_cfg:
        env_path = Path(env_cfg)
        if env_path.exists():
            return env_path

    # Check cwd
    cwd_path = Path.cwd() / "config.toml"
    if cwd_path.exists():
        return cwd_path

    # Check user config
    user_cfg = get_user_config_dir() / "config.toml"
    if user_cfg.exists():
        return user_cfg

    # Check source repo root
    repo_root_cfg = Path(__file__).resolve().parent.parent.parent.parent / "config.toml"
    if repo_root_cfg.exists():
        return repo_root_cfg

    # Check bundled fallback
    bundled_cfg = Path(__file__).resolve().parent / "default_config.toml"
    if bundled_cfg.exists():
        return bundled_cfg

    return None


CONFIG_DIR = Path(__file__).resolve().parent.parent.parent.parent
CONFIG_FILE = find_config_file() or (CONFIG_DIR / "config.toml")


@cache
def _load_config() -> dict[str, Any]:
    """Load and cache config file - O(1) access after initial load."""
    cfg_file = find_config_file()
    if not cfg_file or not cfg_file.exists():
        logger.debug("Config file not found; using defaults.")
        return {}

    try:
        with open(cfg_file, "rb") as f:
            return tomllib.load(f)
    except Exception as e:
        logger.warning("Error reading config file at %s: %s; using defaults.", cfg_file, e)
        return {}


def get_config(path: str, default: Any = None) -> Any:
    """Get config value by dot-notation path. O(1) after load."""
    config = _load_config()
    keys = path.split(".")

    value = config
    for key in keys:
        if isinstance(value, dict):
            value = value.get(key)
        else:
            return default

        if value is None:
            return default

    return value


def get_all_config() -> dict[str, Any]:
    """Get entire config as dict."""
    return _load_config()


def reload_config() -> None:
    """Reload config file (for hot-reload support)."""
    _load_config.cache_clear()
