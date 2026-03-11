
To run benchmarks:


```
uv run pytest tests/test_benchmark_create_version.py --benchmark-only --benchmark-columns 'mean' --benchmark-group-by=param
uv run pytest tests/test_benchmark_sort_version.py --benchmark-only --benchmark-columns 'mean'
```