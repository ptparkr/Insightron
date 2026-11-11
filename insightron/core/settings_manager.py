import json
import os
import sys
from pathlib import Path
from typing import Dict, Any, Optional
import logging
from insightron.core.config.loader import get_user_config_dir

# Configure logging
logging.basicConfig(level=logging.INFO)
logger = logging.getLogger(__name__)


def resolve_settings_file(custom_path: Optional[str] = None) -> Path:
    """
    Determine where user settings should be stored.
    1. If an explicit path is provided, use it.
    2. If a local 'user_settings.json' exists in CWD, use it (developer/portable mode).
    3. Otherwise, use standard user config directory (%APPDATA%/Insightron or ~/.config/insightron).
    """
    if custom_path:
        return Path(custom_path)

    local_path = Path.cwd() / "user_settings.json"
    if local_path.exists():
        return local_path

    user_cfg_dir = get_user_config_dir()
    return user_cfg_dir / "user_settings.json"


class SettingsManager:
    """
    Manages application GUI settings and persistence in a FOSS-friendly,
    cross-platform manner.
    """

    def __init__(self, config_file: Optional[str] = None):
        self.config_file = resolve_settings_file(config_file)
        self.settings = self._load_settings()

    def _load_settings(self) -> Dict[str, Any]:
        """Load settings from JSON file."""
        default_settings = {
            "model": "medium",
            "language": "English - en",
            "formatting": "Auto (Smart Paragraphs)",
            "theme": "Dark",
            "last_folder": str(Path.home()),
        }

        if not self.config_file.exists():
            return default_settings

        try:
            with open(self.config_file, "r", encoding="utf-8") as f:
                saved_settings = json.load(f)
                return {**default_settings, **saved_settings}
        except Exception as e:
            logger.error("Failed to load settings: %s", e)
            return default_settings

    def save_settings(self):
        """Save current settings to JSON file."""
        try:
            self.config_file.parent.mkdir(parents=True, exist_ok=True)
            with open(self.config_file, "w", encoding="utf-8") as f:
                json.dump(self.settings, f, indent=4)
            logger.info("Settings saved successfully to %s", self.config_file)
        except Exception as e:
            logger.error("Failed to save settings: %s", e)

    def get(self, key: str, default: Any = None) -> Any:
        """Get a setting value."""
        return self.settings.get(key, default)

    def set(self, key: str, value: Any):
        """Set a setting value and save."""
        self.settings[key] = value
        self.save_settings()
