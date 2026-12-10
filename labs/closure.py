"""Reflexive transitive closure on a finite directed graph."""
from collections import deque
from itertools import product
import unittest

Edge = tuple[int, int]


def closure(n: int, edges: list[Edge]) -> set[Edge]:
    """Compute reachability by a queue per source. Vertices are range(n)."""
    if n < 0:
        raise ValueError("negative vertex count")
    neighbors: list[list[int]] = [[] for _ in range(n)]
    for a, b in edges:
        if not (0 <= a < n and 0 <= b < n):
            raise ValueError("invalid vertex")
        neighbors[a].append(b)
    reachable = set()
    for source in range(n):
        seen = {source}
        todo = deque([source])
        while todo:
            for nxt in neighbors[todo.popleft()]:
                if nxt not in seen:
                    seen.add(nxt)
                    todo.append(nxt)
        reachable.update((source, target) for target in seen)
    return reachable


def matrix_oracle(n: int, edges: list[Edge]) -> set[Edge]:
    """Independent dynamic program: add one allowed intermediate at a time."""
    matrix = [[a == b for b in range(n)] for a in range(n)]
    for a, b in edges:
        matrix[a][b] = True
    for k in range(n):
        for a in range(n):
            for b in range(n):
                matrix[a][b] |= matrix[a][k] and matrix[k][b]
    return {(a, b) for a, b in product(range(n), repeat=2) if matrix[a][b]}


class ClosureTest(unittest.TestCase):
    def test_every_three_vertex_graph(self):
        pairs = list(product(range(3), repeat=2))
        for mask in range(1 << len(pairs)):
            edges = [e for i, e in enumerate(pairs) if (mask >> i) & 1]
            got = closure(3, edges)
            self.assertEqual(got, matrix_oracle(3, edges))
            self.assertTrue(set(edges) <= got)
            for a, b, c in product(range(3), repeat=3):
                if (a, b) in got and (b, c) in got:
                    self.assertIn((a, c), got)

    def test_empty_and_invalid(self):
        self.assertEqual(closure(0, []), set())
        with self.assertRaises(ValueError):
            closure(3, [(-1, 0)])


if __name__ == "__main__":
    got = closure(4, [(0, 1), (1, 2), (2, 1)])
    print(f"ordered pairs: {len(got)}")
