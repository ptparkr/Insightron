import pytest
from insightron.core.resources import get_resource_pool, WorkloadType


@pytest.mark.unit
def test_resource_pool_quota():
    pool = get_resource_pool()
    quota = pool.get_quota()

    assert quota.cpu_cores >= 1
    assert quota.memory_gb > 0


@pytest.mark.unit
def test_resource_pool_recommendations():
    pool = get_resource_pool()
    workers = pool.recommend_worker_count("medium")
    assert workers >= 1

    health = pool.check_health()
    assert "status" in health
