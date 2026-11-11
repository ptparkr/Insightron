import pytest
from pathlib import Path
from insightron.core.config.loader import (
    get_user_config_dir,
    get_user_data_dir,
    find_config_file,
    get_config,
    get_all_config,
)
from insightron.core.config import get_config_manager


@pytest.mark.unit
def test_user_directories():
    config_dir = get_user_config_dir()
    data_dir = get_user_data_dir()
    assert isinstance(config_dir, Path)
    assert isinstance(data_dir, Path)
    assert "Insightron" in str(config_dir) or "insightron" in str(config_dir)


@pytest.mark.unit
def test_find_config_file():
    cfg = find_config_file()
    assert cfg is not None
    assert cfg.exists()


@pytest.mark.unit
def test_get_config_defaults():
    model_name = get_config("model.name", "medium")
    assert model_name in [
        "tiny",
        "base",
        "small",
        "medium",
        "large",
        "large-v2",
        "large-v3",
        "large-v3-turbo",
        "distil-medium.en",
        "distil-large-v2",
    ]


@pytest.mark.unit
def test_config_manager_singleton():
    cm1 = get_config_manager()
    cm2 = get_config_manager()
    assert cm1 is cm2
    assert cm1.model.name is not None
