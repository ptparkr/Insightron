import pytest
from pathlib import Path
from insightron.core.settings_manager import SettingsManager, resolve_settings_file


@pytest.mark.unit
def test_resolve_settings_file(tmp_path):
    custom = tmp_path / "custom_settings.json"
    resolved = resolve_settings_file(str(custom))
    assert resolved == custom


@pytest.mark.unit
def test_settings_load_and_save(tmp_path):
    custom = tmp_path / "test_settings.json"
    sm = SettingsManager(config_file=str(custom))

    # Check defaults
    assert sm.get("model") == "medium"
    assert sm.get("theme") == "Dark"

    # Set new setting and verify persistence
    sm.set("theme", "Light")
    assert sm.get("theme") == "Light"
    assert custom.exists()

    # Re-read from disk
    sm2 = SettingsManager(config_file=str(custom))
    assert sm2.get("theme") == "Light"
