# Algorithm catalogue

## sorting

- [`binary_insertion_sort`](../src/sorting/binary_insertion_sort.rs): Stable in-place insertion sort that locates insertion points by binary search; O(n log n) comparisons, O(n^2) moves.
- [`bitonic_sort`](../src/sorting/bitonic_sort.rs): Comparison sorting network that builds and merges bitonic sequences; O(n log^2 n) comparisons, parallel-friendly.
- [`bottom_up_merge_sort`](../src/sorting/bottom_up_merge_sort.rs): Iterative stable merge sort that merges doubling runs; O(n log n) time, O(n) buffer, no recursion.
- [`bubble_sort`](../src/sorting/bubble_sort.rs): Stable in-place exchange sort with early exit, O(n^2) worst case and O(n) on sorted input.
- [`bucket_sort`](../src/sorting/bucket_sort.rs): Distribution sort that scatters floats into n buckets and insertion-sorts each; O(n) expected on uniform input.
- [`cocktail_shaker_sort`](../src/sorting/cocktail_shaker_sort.rs): Bidirectional bubble sort that alternates forward and backward passes; O(n^2) worst case, O(n) on sorted input.
- [`comb_sort`](../src/sorting/comb_sort.rs): Bubble sort variant comparing elements across a gap that shrinks by about 1.3; O(n^2) worst case, fast in practice.
- [`counting_sort`](../src/sorting/counting_sort.rs): Non-comparison sort for bounded integer keys; O(n + k) time and space, stable for keyed elements.
- [`cycle_sort`](../src/sorting/cycle_sort.rs): In-place sort that writes each misplaced element exactly once; O(n^2) time and at most n-1 writes.
- [`dual_pivot_quick_sort`](../src/sorting/dual_pivot_quick_sort.rs): Quicksort that partitions around two pivots into three ranges; O(n log n) average, O(n^2) worst case, O(log n) stack.
- [`flash_sort`](../src/sorting/flash_sort.rs): Distribution sort that maps floats onto about 0.43 n classes and permutes in place, then insertion-sorts; O(n) expected, O(n^2) worst.
- [`gnome_sort`](../src/sorting/gnome_sort.rs): Stable exchange sort that steps forward and swaps backward; O(n^2) worst case, O(n) on sorted input.
- [`heap_sort`](../src/sorting/heap_sort.rs): In-place sort that builds a binary max-heap and drains it; O(n log n) worst case with O(1) extra space.
- [`insertion_sort`](../src/sorting/insertion_sort.rs): Stable in-place sort that grows a sorted prefix; O(n^2) worst case and O(n) on nearly sorted input.
- [`intro_sort`](../src/sorting/intro_sort.rs): Quicksort with a depth limit that switches to heap sort, plus insertion sort for small slices; O(n log n) worst case.
- [`merge_sort`](../src/sorting/merge_sort.rs): Stable divide-and-conquer sort with guaranteed O(n log n) time and O(n) auxiliary space.
- [`odd_even_sort`](../src/sorting/odd_even_sort.rs): Brick sort: alternating disjoint compare-swap phases that parallelise well; O(n^2) worst case, O(n) on sorted input.
- [`pancake_sort`](../src/sorting/pancake_sort.rs): Sort using only prefix reversals, placing the maximum at the end each pass; O(n^2) time, at most 2(n-1) flips.
- [`patience_sort`](../src/sorting/patience_sort.rs): Pile-based sort that deals elements into stacks and merges them with a heap; O(n log n) time, O(n) space.
- [`pigeonhole_sort`](../src/sorting/pigeonhole_sort.rs): Counting-style sort that drops each integer into a hole for its key; O(n + k) time and O(k) space for key span k.
- [`quick_sort`](../src/sorting/quick_sort.rs): In-place partitioning sort with O(n log n) average time, O(log n) stack, and O(n^2) worst case.
- [`radix_sort_lsd`](../src/sorting/radix_sort_lsd.rs): Stable least-significant-digit radix sort over u32 using byte digits; O(4(n + 256)) time, O(n) space.
- [`radix_sort_msd`](../src/sorting/radix_sort_msd.rs): Recursive most-significant-digit radix sort over u32 bytes; O(d n) worst case with insertion sort for small buckets.
- [`selection_sort`](../src/sorting/selection_sort.rs): In-place sort that repeatedly selects the minimum, O(n^2) time in every case and at most n-1 swaps.
- [`shell_sort`](../src/sorting/shell_sort.rs): In-place gapped insertion sort; O(n^(3/2)) worst case with Knuth's gap sequence, O(1) extra space.
- [`stooge_sort`](../src/sorting/stooge_sort.rs): Recursive sort that repeatedly sorts overlapping two-thirds; O(n^2.71) time, included as a classic teaching example.
- [`strand_sort`](../src/sorting/strand_sort.rs): Sort that peels off sorted strands and merges them into the result; O(n^2) worst case, O(n) on sorted input.
- [`three_way_quick_sort`](../src/sorting/three_way_quick_sort.rs): Quicksort with a Dijkstra three-way partition that groups equal keys, so many duplicates are cheap to sort.
- [`tim_sort`](../src/sorting/tim_sort.rs): Stable hybrid sort: detects natural runs, extends short ones by insertion, then merges; O(n log n) worst case, O(n) on presorted input.
- [`tree_sort`](../src/sorting/tree_sort.rs): Inserts elements into a binary search tree and reads them back in order; O(n log n) average, O(n^2) worst, O(n) space.

## searching

- [`binary_search_on_answer`](../src/searching/binary_search_on_answer.rs): Finds the smallest or largest integer in a range where a monotone predicate flips; O(log range) predicate calls.
- [`binary_search`](../src/searching/binary_search.rs): Finds a target in a sorted slice by halving the range each step; O(log n) time, O(1) space.
- [`count_occurrences`](../src/searching/count_occurrences.rs): Counts how many times a value appears in a sorted slice using two binary searches; O(log n) time, O(1) space.
- [`exponential_search`](../src/searching/exponential_search.rs): Doubles a probe index until it passes the target, then binary searches that window; O(log i) time for a match at index i.
- [`fibonacci_search`](../src/searching/fibonacci_search.rs): Searches a sorted slice by splitting it at Fibonacci offsets instead of halves; O(log n) time, O(1) space, no division.
- [`find_peak_element`](../src/searching/find_peak_element.rs): Binary search for a local maximum, where an element is at least its right neighbour and greater than its left; O(log n) time.
- [`golden_section_search`](../src/searching/golden_section_search.rs): Minimises a unimodal function on an interval by shrinking it by the golden ratio each step; O(log(1/tol)) evaluations.
- [`interpolation_search`](../src/searching/interpolation_search.rs): Probes a sorted integer slice at the position its value would suggest by linear interpolation; O(log log n) expected on uniform data, O(n) worst case.
- [`jump_search`](../src/searching/jump_search.rs): Jumps through a sorted slice in blocks of about sqrt(n), then scans one block linearly; O(sqrt n) time, O(1) space.
- [`kth_smallest_two_sorted`](../src/searching/kth_smallest_two_sorted.rs): Finds the k-th smallest element across two sorted slices without merging them; O(log min(m, n)) time, O(1) space.
- [`linear_search`](../src/searching/linear_search.rs): Scans a slice front to back until an element matches; O(n) time, O(1) space, works on unsorted data.
- [`lower_bound`](../src/searching/lower_bound.rs): Returns the first position whose element is not less than a target in a sorted slice; O(log n) time, O(1) space.
- [`median_of_medians`](../src/searching/median_of_medians.rs): Deterministic linear-time selection: a median-of-medians pivot guarantees a constant fraction is discarded; O(n) worst case.
- [`quickselect`](../src/searching/quickselect.rs): Finds the k-th smallest element by partitioning around pivots and recursing into one side; O(n) expected, O(n^2) worst.
- [`rotated_binary_search`](../src/searching/rotated_binary_search.rs): Binary search in a sorted slice that was rotated at an unknown pivot; O(log n) time for distinct values, O(1) space.
- [`saddleback_search`](../src/searching/saddleback_search.rs): Staircase search in a matrix sorted along rows and columns, starting from the top-right corner; O(m + n) time.
- [`search_sorted_matrix`](../src/searching/search_sorted_matrix.rs): Finds a value in a matrix whose rows are sorted, by binary searching each row in turn; O(m log n) time, O(1) space.
- [`sentinel_linear_search`](../src/searching/sentinel_linear_search.rs): Linear search that appends the target as a sentinel so the scan needs no bounds check; O(n) time, O(1) extra space.
- [`ternary_search`](../src/searching/ternary_search.rs): Splits a sorted slice into thirds and discards two of them per step; O(log n) time, O(1) space.
- [`upper_bound`](../src/searching/upper_bound.rs): Returns the first position whose element is greater than a target in a sorted slice; O(log n) time, O(1) space.

## bits

- [`bit_set`](../src/bits/bit_set.rs): Fixed-capacity set of indices packed into u64 words; O(1) insert, remove and lookup, O(capacity / 64) to count.
- [`count_leading_zeros`](../src/bits/count_leading_zeros.rs): Number of zero bits above the most significant set bit of a u32, 32 for zero; O(32) linear scan refined to O(log 32) binary halving.
- [`gray_code`](../src/bits/gray_code.rs): Reflected binary Gray code encode and decode; consecutive codes differ in exactly one bit. O(1) per value for 64-bit words.
- [`hamming_distance`](../src/bits/hamming_distance.rs): Number of differing bit positions between two values via XOR and bit clearing, O(d) for d differing bits.
- [`is_power_of_two`](../src/bits/is_power_of_two.rs): Tests whether a u64 is a power of two with one AND and one subtraction; O(1). The refinement adds a power-of-four test.
- [`next_power_of_two`](../src/bits/next_power_of_two.rs): Smallest power of two that is at least a value, found from the leading-zero count; O(1), returns None on overflow.
- [`popcount`](../src/bits/popcount.rs): Counts set bits in a u64; Kernighan's loop runs once per set bit, and the SWAR form runs in constant time.
- [`reverse_bits`](../src/bits/reverse_bits.rs): Reverses the bit order of a u32; bit-by-bit in O(32), then mask-and-swap in O(log 32) steps with no branches.
- [`single_number`](../src/bits/single_number.rs): Finds the one value that is not repeated, when every other value appears twice, by XOR-ing everything; O(n) time, O(1) space.
- [`subset_enumeration`](../src/bits/subset_enumeration.rs): Lists every subset of a slice by treating each bitmask as an inclusion pattern; O(n 2^n) time for n items.

## graph

- [`a_star_grid`](../src/graph/a_star_grid.rs): Heuristic shortest paths on a grid of walls using Manhattan distance, O(E log V) with far fewer expansions than Dijkstra.
- [`adjacency_list`](../src/graph/adjacency_list.rs): Builds directed or undirected adjacency lists from edge lists in O(V + E), with degree and transpose helpers.
- [`articulation_points`](../src/graph/articulation_points.rs): Cut vertices of an undirected graph with the low-link DFS, handling the DFS root separately, in O(V + E).
- [`bellman_ford`](../src/graph/bellman_ford.rs): Single-source shortest paths over edge lists with negative weights in O(V * E), detecting reachable negative cycles.
- [`bfs`](../src/graph/bfs.rs): Level-order graph traversal giving visit order, unweighted shortest distances and shortest paths in O(V + E).
- [`bidirectional_bfs`](../src/graph/bidirectional_bfs.rs): Fewest-edge path in a directed graph by simultaneous forward and backward breadth-first searches, O(n + m) worst case.
- [`bipartite_check`](../src/graph/bipartite_check.rs): Tests whether an undirected graph can be two-coloured by BFS in O(V + E) and returns the bipartition sides.
- [`boruvka_mst`](../src/graph/boruvka_mst.rs): Minimum spanning tree by parallel cheapest-edge rounds with union-find in O(E log V), plus a forest variant.
- [`bridges`](../src/graph/bridges.rs): Finds bridge edges of an undirected multigraph with an iterative low-link DFS in O(V + E).
- [`centroid_decomposition`](../src/graph/centroid_decomposition.rs): Recursive split of a tree at its centroids into a centroid tree of depth at most log2 n, O(n log n) time.
- [`connected_components`](../src/graph/connected_components.rs): Labels the connected components of an undirected graph with BFS in O(V + E), plus per-component sizes.
- [`dfs`](../src/graph/dfs.rs): Iterative depth-first traversal with preorder, postorder and whole-graph postorder in O(V + E).
- [`dijkstra`](../src/graph/dijkstra.rs): Shortest paths from one source over non-negative weights using a binary heap, in O((V + E) log V).
- [`dinic`](../src/graph/dinic.rs): Maximum flow by repeated BFS level graphs and blocking-flow DFS on a residual network; O(V^2 E) worst case, faster on typical inputs.
- [`directed_cycle_detection`](../src/graph/directed_cycle_detection.rs): Detects cycles in directed graphs with a three-colour iterative DFS in O(V + E), optionally returning the cycle.
- [`edmonds_karp`](../src/graph/edmonds_karp.rs): Maximum flow in a capacitated directed network by shortest augmenting paths in O(V * E^2), with a minimum cut helper.
- [`floyd_warshall`](../src/graph/floyd_warshall.rs): All-pairs shortest paths over weighted directed edges with negative weights in O(V^3), with negative cycle detection.
- [`greedy_coloring`](../src/graph/greedy_coloring.rs): Proper vertex colouring by assigning each vertex the smallest colour unused by its neighbours, O(n + m) time.
- [`hamiltonian_path`](../src/graph/hamiltonian_path.rs): Finds a directed path that visits every vertex exactly once by backtracking; exponential worst case, fine for small graphs.
- [`held_karp_tsp`](../src/graph/held_karp_tsp.rs): Exact travelling salesman solver by bitmask dynamic programming, O(2^n * n^2) time and O(2^n * n) space.
- [`hierholzer_euler_path`](../src/graph/hierholzer_euler_path.rs): Finds an Eulerian path or circuit in a directed multigraph by splicing closed walks; O(V + E) time.
- [`hopcroft_karp`](../src/graph/hopcroft_karp.rs): Maximum bipartite matching by augmenting along many shortest paths per phase; O(E sqrt V) time.
- [`hungarian`](../src/graph/hungarian.rs): Minimum-cost assignment of rows to distinct columns using potentials and augmenting paths; O(n^2 m) for an n-by-m cost matrix with n <= m.
- [`johnson`](../src/graph/johnson.rs): All-pairs shortest paths on sparse graphs with negative weights in O(V * E log V), via Bellman-Ford reweighting and Dijkstra.
- [`kosaraju_scc`](../src/graph/kosaraju_scc.rs): Strongly connected components via two DFS passes over a graph and its reverse in O(V + E), returned in topological order.
- [`kruskal_mst`](../src/graph/kruskal_mst.rs): Minimum spanning tree by sorting edges and joining components with union-find in O(E log E), plus a forest variant.
- [`lca_binary_lifting`](../src/graph/lca_binary_lifting.rs): Lowest common ancestor, k-th ancestor and tree distance queries via binary lifting, O(n log n) preprocessing and O(log n) per query.
- [`prim_mst`](../src/graph/prim_mst.rs): Minimum spanning tree grown from a root with a binary heap in O(E log V), plus a forest variant for disconnected graphs.
- [`spfa`](../src/graph/spfa.rs): Shortest Path Faster Algorithm: queue-based Bellman-Ford for single-source shortest paths with negative weights, O(n m) worst case and negative cycle detection.
- [`tarjan_scc`](../src/graph/tarjan_scc.rs): Strongly connected components of a directed graph with one iterative DFS and low-link values in O(V + E).
- [`topological_sort_dfs`](../src/graph/topological_sort_dfs.rs): Topological ordering by reverse DFS finishing times in O(V + E), with back-edge cycle reporting.
- [`topological_sort_kahn`](../src/graph/topological_sort_kahn.rs): Orders a directed graph so every edge goes forward, using in-degree removal in O(V + E); reports cycles.
- [`tree_diameter`](../src/graph/tree_diameter.rs): Longest path in an unweighted tree found with two BFS passes, O(n) time and O(n) space.
- [`two_sat`](../src/graph/two_sat.rs): Satisfiability of two-literal CNF formulas via implication graph and strongly connected components, O(n + m) time.
- [`undirected_cycle_detection`](../src/graph/undirected_cycle_detection.rs): Detects cycles in undirected graphs with union-find in near-linear time, and extracts a spanning forest.

## geometry

- [`bounding_box`](../src/geometry/bounding_box.rs): Smallest axis-aligned box around a point set with inclusive corners, in O(n) time.
- [`circumcircle`](../src/geometry/circumcircle.rs): Circle through three points via the determinant formula, with a scale-aware degeneracy check, O(1).
- [`closest_pair`](../src/geometry/closest_pair.rs): Minimum distance between any two points via divide and conquer on x-sorted input, O(n log n).
- [`graham_scan`](../src/geometry/graham_scan.rs): Convex hull by sorting around the lowest point and a stack walk, in O(n log n) time.
- [`haversine`](../src/geometry/haversine.rs): Great-circle distance between two latitude/longitude points on a sphere, in O(1) time.
- [`heron_triangle_area`](../src/geometry/heron_triangle_area.rs): Area of a triangle from its three sides via Heron's formula, in O(1) time.
- [`is_convex_polygon`](../src/geometry/is_convex_polygon.rs): Checks whether a polygon's vertices turn one way and wind once, in O(n) time.
- [`jarvis_march`](../src/geometry/jarvis_march.rs): Gift wrapping convex hull that walks hull vertices one at a time, O(nh) time where h is the hull size.
- [`line_intersection`](../src/geometry/line_intersection.rs): Intersection of two infinite lines or closed segments using parametric form with a relative parallel tolerance, O(1).
- [`manhattan_chebyshev`](../src/geometry/manhattan_chebyshev.rs): Grid (L1) and king-move (L-infinity) distances between integer points, in O(d) time.
- [`minimum_enclosing_circle`](../src/geometry/minimum_enclosing_circle.rs): Smallest circle containing all points via Welzl's randomized incremental algorithm with a fixed-seed shuffle, expected O(n).
- [`monotone_chain_hull`](../src/geometry/monotone_chain_hull.rs): Andrew's monotone chain: sort by x then y, build lower and upper chains, in O(n log n) time.
- [`orientation`](../src/geometry/orientation.rs): Classifies the turn of three points as clockwise, counter-clockwise or collinear in O(1).
- [`pick_theorem`](../src/geometry/pick_theorem.rs): Counts boundary and interior lattice points of a simple lattice polygon, in O(n log C) time.
- [`point_in_polygon`](../src/geometry/point_in_polygon.rs): Ray casting test for whether a point lies inside a simple polygon, in O(n) time and O(1) space.
- [`point_segment_distance`](../src/geometry/point_segment_distance.rs): Shortest distance from a point to a line segment via projection clamped to the segment, O(1).
- [`point`](../src/geometry/point.rs): 2D point and vector type with arithmetic, dot and cross products, and distances in O(1).
- [`polygon_centroid`](../src/geometry/polygon_centroid.rs): Area centroid of a simple polygon via the shoelace-weighted formula, with a relative zero-area check, O(n).
- [`polygon_perimeter`](../src/geometry/polygon_perimeter.rs): Sum of closed polygon edge lengths with wrap-around from the last vertex to the first, O(n).
- [`rectangle_overlap`](../src/geometry/rectangle_overlap.rs): Intersection and overlap test for axis-aligned rectangles, in O(1) time.
- [`rotating_calipers`](../src/geometry/rotating_calipers.rs): Farthest pair of vertices in a convex polygon found in O(n) by walking two calipers around the hull.
- [`segment_intersection`](../src/geometry/segment_intersection.rs): Tests whether two line segments intersect using orientation tests, in O(1).
- [`shoelace_area`](../src/geometry/shoelace_area.rs): Signed and unsigned polygon area via the shoelace formula, in O(n) time and O(1) space.
- [`sutherland_hodgman`](../src/geometry/sutherland_hodgman.rs): Clips a polygon against a convex clip polygon one edge at a time, in O(n * m) time.
- [`vector_angle`](../src/geometry/vector_angle.rs): Unsigned angle between two 2D vectors via atan2 of cross and dot products, in O(1) time.

## strings

- [`aho_corasick`](../src/strings/aho_corasick.rs): Multi-pattern substring search over a trie with failure links, O(n + z) search after O(total pattern length) build.
- [`anagram`](../src/strings/anagram.rs): Anagram test by comparing sorted characters, and grouping of anagram families, O(n log n) per word.
- [`boyer_moore_horspool`](../src/strings/boyer_moore_horspool.rs): Right-to-left substring search with a bad-character shift table, O(n * m) worst case and sublinear on typical text.
- [`burrows_wheeler`](../src/strings/burrows_wheeler.rs): Reversible block-sorting transform of bytes via sorted cyclic rotations, O(n log^2 n) encode and O(n + 256) decode.
- [`case_conversion`](../src/strings/case_conversion.rs): Splits identifiers into words and converts them to snake, kebab, camel, Pascal and title case in O(n) time.
- [`damerau_levenshtein`](../src/strings/damerau_levenshtein.rs): Edit distance that also counts adjacent transpositions as one edit, O(n * m) time and O(n * m) space.
- [`hamming_str`](../src/strings/hamming_str.rs): Counts differing positions between equal-length strings by Unicode scalar value, O(n) time and O(1) space.
- [`jaro_winkler`](../src/strings/jaro_winkler.rs): Jaro string similarity with a Winkler prefix bonus, scoring typo-tolerant name matches in O(|a| * |b|) worst-case time.
- [`kmp`](../src/strings/kmp.rs): Linear-time substring search driven by a prefix failure table, O(n + m) time and O(m) space.
- [`lcp_array`](../src/strings/lcp_array.rs): Longest-common-prefix array of adjacent suffixes via Kasai's algorithm, O(n) time given the suffix array.
- [`levenshtein`](../src/strings/levenshtein.rs): Minimum insertions, deletions and substitutions between two sequences, O(n * m) time and O(min(n, m)) space.
- [`longest_common_prefix`](../src/strings/longest_common_prefix.rs): Longest prefix shared by a list of strings, found by shrinking the first word, O(S) time and O(1) extra space.
- [`longest_common_substring`](../src/strings/longest_common_substring.rs): Longest contiguous run shared by two sequences via rolling-row dynamic programming, O(n * m) time and O(m) space.
- [`longest_unique_substring`](../src/strings/longest_unique_substring.rs): Sliding window over a string that returns its longest run of distinct characters, in O(n) expected time.
- [`manacher`](../src/strings/manacher.rs): Linear-time longest palindromic substring using mirrored radii, O(n) time and O(n) space.
- [`minimum_window_substring`](../src/strings/minimum_window_substring.rs): Shortest substring covering every character of a target, found with a sliding window and a missing-count, O(n + m) time.
- [`palindrome`](../src/strings/palindrome.rs): Two-pointer palindrome tests for slices and phrases, O(n) time with early exit on the first mismatch.
- [`polynomial_hash`](../src/strings/polynomial_hash.rs): Prefix-hash substring hashing with O(1) queries after O(n) preprocessing, using a modular polynomial hash.
- [`rabin_karp`](../src/strings/rabin_karp.rs): Substring search with a rolling polynomial hash, O(n + m) expected time and O(1) extra space.
- [`regex_match`](../src/strings/regex_match.rs): Anchored full-match for patterns with '.' and 'x*', using a set-of-positions dynamic programme, O(p * t) time.
- [`reverse_words`](../src/strings/reverse_words.rs): Reverses word order in a string by splitting on whitespace, O(n) time and O(n) space.
- [`rotation_check`](../src/strings/rotation_check.rs): Tests whether one sequence is a cyclic rotation of another, O(n) time via a KMP search over the doubled input.
- [`run_length_encoding`](../src/strings/run_length_encoding.rs): Count-prefixed run compression for text with checked decoding, O(n) time to encode and decode.
- [`soundex`](../src/strings/soundex.rs): American Soundex phonetic code: a letter plus three digits that group similar-sounding names, in O(n) time.
- [`suffix_array`](../src/strings/suffix_array.rs): Lexicographically sorted suffix start positions by prefix doubling, O(n log^2 n) time and O(n) space.
- [`text_justify`](../src/strings/text_justify.rs): Greedy full justification of words into fixed-width lines, O(n) time for n words and O(width) extra space per line.
- [`trie`](../src/strings/trie.rs): Prefix tree of words with membership, prefix tests and sorted completion, O(L) per word of length L.
- [`wildcard_match`](../src/strings/wildcard_match.rs): Glob-style matching with ? and * using star backtracking, O(n * m) worst case with no recursion.
- [`word_frequency`](../src/strings/word_frequency.rs): Case-insensitive word counts over alphabetic runs, with top-n ranking, O(n log w) time and O(w) space.
- [`z_function`](../src/strings/z_function.rs): Linear-time Z-array construction and pattern search, O(n + m) time and O(n + m) space.

## cipher

- [`adler32`](../src/cipher/adler32.rs): RFC 1950 Adler-32 checksum from two running sums modulo 65521, linear time with constant state.
- [`affine`](../src/cipher/affine.rs): Monoalphabetic cipher x -> a*x + b mod 26 over letters, with keys validated by gcd and decryption via modular inverse, O(n) time.
- [`atbash`](../src/cipher/atbash.rs): Monoalphabetic cipher that maps A to Z and B to Y, self-inverse, in O(n) time.
- [`autokey`](../src/cipher/autokey.rs): Polyalphabetic cipher whose key stream is the keyword followed by the plaintext itself, O(n) time.
- [`bacon`](../src/cipher/bacon.rs): Baconian steganographic code that writes each letter as a 5-symbol A/B group, linear time in the text length.
- [`base32`](../src/cipher/base32.rs): RFC 4648 Base32 encoding and decoding with padding, linear time and a 8/5 size expansion.
- [`base64`](../src/cipher/base64.rs): RFC 4648 standard Base64 encoding and decoding with padding, linear time and a 4/3 size expansion.
- [`beaufort`](../src/cipher/beaufort.rs): Reciprocal polyalphabetic substitution C = K - P mod 26 over a repeating key, self-inverse, in O(n) time.
- [`bifid`](../src/cipher/bifid.rs): Polybius-square cipher that mixes row and column coordinates across the message; O(n) time and space.
- [`caesar`](../src/cipher/caesar.rs): Shifts ASCII letters by a fixed amount modulo 26, with decryption and brute-force search, in O(n) time.
- [`columnar_transposition`](../src/cipher/columnar_transposition.rs): Keyed transposition that writes text in rows under a key and reads the columns in alphabetical key order, O(n) time for a key of length k.
- [`crc32`](../src/cipher/crc32.rs): IEEE 802.3 CRC-32 with the reflected polynomial 0xEDB88320, bitwise then table-driven, O(n) time and O(1) state.
- [`djb2`](../src/cipher/djb2.rs): Daniel J. Bernstein's 32-bit string hash that computes hash * 33 + byte from seed 5381, O(n) time and O(1) state.
- [`fnv1a`](../src/cipher/fnv1a.rs): 32-bit Fowler-Noll-Vo 1a hash: XOR each byte then multiply by the FNV prime, O(n) time and O(1) state.
- [`hex`](../src/cipher/hex.rs): Byte to hexadecimal text conversion in both directions, linear time with a 2x size expansion.
- [`hill`](../src/cipher/hill.rs): Block cipher over A-Z that multiplies letter blocks by an invertible key matrix mod 26.
- [`isbn`](../src/cipher/isbn.rs): ISBN-10 and ISBN-13 check-digit validation and ISBN-10 to ISBN-13 conversion, in O(n) time.
- [`luhn`](../src/cipher/luhn.rs): Luhn mod-10 validation and check-digit generation for card and identifier numbers, in O(n) time.
- [`morse`](../src/cipher/morse.rs): International Morse encoding and decoding for letters and digits, with words separated by slashes, linear time in the text length.
- [`one_time_pad`](../src/cipher/one_time_pad.rs): XOR one-time pad with a stateful pad that never reuses key bytes, in O(n) time.
- [`percent_encoding`](../src/cipher/percent_encoding.rs): URL percent-encoding per RFC 3986 with strict decoding and form-style plus handling; O(n) time.
- [`playfair`](../src/cipher/playfair.rs): Digraph substitution over a 5x5 key square with J folded into I, encrypt and decrypt in O(n) time for a 25-letter square.
- [`polybius`](../src/cipher/polybius.rs): Encodes letters as row and column digit pairs on a 5x5 grid with J folded into I, linear time in the text length.
- [`porta`](../src/cipher/porta.rs): Polyalphabetic cipher with 13 self-inverse alphabets chosen by key letter pairs; O(n) time.
- [`rail_fence`](../src/cipher/rail_fence.rs): Zig-zag transposition across a number of rails, encrypted by reading rails in turn, in O(n) time and space.
- [`rot13`](../src/cipher/rot13.rs): Self-inverse letter rotation by 13 places, applied to text or bytes in O(n) time.
- [`scytale`](../src/cipher/scytale.rs): Columnar transposition cipher modelled on the Spartan scytale rod, in O(n) time.
- [`substitution`](../src/cipher/substitution.rs): Monoalphabetic cipher that maps each letter through a 26-letter permutation key; O(n) time.
- [`vigenere`](../src/cipher/vigenere.rs): Polyalphabetic substitution that shifts each letter by a repeating keyword, with O(n + k) encryption and decryption.
- [`xor_cipher`](../src/cipher/xor_cipher.rs): Repeating-key XOR over bytes, self-inverse with the same key, in O(n) time and O(n) space.

## math

- [`base_conversion`](../src/math/base_conversion.rs): Conversion between u64 and digit strings in bases 2 to 36, with checked parsing; O(digits) time and space.
- [`binomial`](../src/math/binomial.rs): Binomial coefficients via the multiplicative formula with exact intermediate division; O(min(k, n-k)) time, O(1) space.
- [`catalan`](../src/math/catalan.rs): Catalan numbers via the exact recurrence C(k+1) = C(k) * 2(2k+1) / (k+2); O(n) time, O(1) space.
- [`chinese_remainder`](../src/math/chinese_remainder.rs): Combines congruences x ≡ a (mod m) into one solution modulo their lcm, allowing non-coprime moduli; O(k log m) time for k congruences, O(1) space.
- [`collatz`](../src/math/collatz.rs): Step count of the Collatz map until reaching 1, with overflow reported as None; O(steps) time, O(1) space.
- [`combinations`](../src/math/combinations.rs): All k-element subsets of a slice in lexicographic order of positions, by pruned backtracking; O(k * C(n, k)) time.
- [`derangements`](../src/math/derangements.rs): Counts and lists permutations with no fixed point using the D(n) recurrence; O(n) count.
- [`digital_root`](../src/math/digital_root.rs): Repeated digit sum of an integer, computed in closed form as 1 + (n - 1) mod 9; O(1) time and space.
- [`euler_totient`](../src/math/euler_totient.rs): Euler's totient by trial-division factorisation in O(sqrt(n)) time, plus a sieve that tabulates phi up to a limit in O(limit log log limit).
- [`extended_gcd`](../src/math/extended_gcd.rs): Bezout coefficients via the extended Euclidean algorithm, plus linear Diophantine solving; O(log min(a, b)) time, O(1) space.
- [`factorial_trailing_zeros`](../src/math/factorial_trailing_zeros.rs): Counts trailing zeros of n! in any base using Legendre's formula; O(log n) time.
- [`fibonacci_doubling`](../src/math/fibonacci_doubling.rs): Fibonacci numbers via the fast-doubling identities; O(log n) arithmetic operations, O(1) space, with overflow reported as None.
- [`gcd_lcm`](../src/math/gcd_lcm.rs): Euclidean algorithm for gcd, with lcm derived from it; O(log min(a, b)) time, O(1) space.
- [`integer_partitions`](../src/math/integer_partitions.rs): Counts and lists the ways to write n as an unordered sum of positive integers; O(n^2) count.
- [`integer_sqrt`](../src/math/integer_sqrt.rs): Floor square root of a u64 by Newton iteration in integers, starting from a power of two; O(log log n) steps after a good start, O(1) space.
- [`karatsuba`](../src/math/karatsuba.rs): Divide-and-conquer multiplication of big integers using three half-size products; O(n^1.585) time.
- [`matrix_fibonacci`](../src/math/matrix_fibonacci.rs): Fibonacci numbers via 2x2 matrix power by squaring; O(log n) time, O(1) space, with overflow reported as None.
- [`miller_rabin`](../src/math/miller_rabin.rs): Deterministic Miller-Rabin primality test for all u64 using twelve fixed bases; O(log n) squarings per base, O(1) space.
- [`mod_inverse`](../src/math/mod_inverse.rs): Modular inverse via the extended Euclidean algorithm; O(log m) time, O(1) space.
- [`mod_pow`](../src/math/mod_pow.rs): Square-and-multiply exponentiation modulo any u64; O(log exp) multiplications, O(1) space.
- [`next_permutation`](../src/math/next_permutation.rs): In-place successor of a slice in lexicographic order via pivot and suffix reversal; O(n) time per call, O(1) space.
- [`pascal_triangle`](../src/math/pascal_triangle.rs): Rows of binomial coefficients built additively; O(n^2) per row, O(n) space.
- [`perfect_number`](../src/math/perfect_number.rs): Perfect, deficient and abundant numbers from the sum of proper divisors, found by pairing divisors up to sqrt(n); O(sqrt(n)) time, O(1) space.
- [`permutations`](../src/math/permutations.rs): All permutations of a slice, generated by backtracking in lexicographic order of positions; O(n * n!) time and output space.
- [`pollard_rho`](../src/math/pollard_rho.rs): Pollard's rho method for finding a nontrivial factor of a u64; expected O(sqrt(p)) steps for smallest prime factor p, O(1) space.
- [`prime_factorization`](../src/math/prime_factorization.rs): Prime factorisation of a u64 by trial division up to sqrt(n); O(sqrt(n)) time worst case, O(log n) output.
- [`roman_numerals`](../src/math/roman_numerals.rs): Conversion between integers 1..=3999 and canonical Roman numerals via a value table and right-to-left parsing; O(1) time.
- [`segmented_sieve`](../src/math/segmented_sieve.rs): Primes in an arbitrary window [low, high] using base primes up to sqrt(high); O((high - low) log log high) time, O(high - low) space.
- [`sieve_of_eratosthenes`](../src/math/sieve_of_eratosthenes.rs): Lists all primes up to a limit by crossing out composites; O(n log log n) time, O(n) space.
- [`stirling`](../src/math/stirling.rs): Stirling numbers S(n, k) by an in-place row recurrence over columns up to k, with overflow reported as None; O(n k) time, O(k) space.

## numeric

- [`bisection`](../src/numeric/bisection.rs): Finds a root of a continuous function in a sign-changing bracket by halving the interval; linear convergence, O(log(1/tol)) evaluations.
- [`central_tendency`](../src/numeric/central_tendency.rs): Mean, median and mode of a slice; O(n) mean and median, O(n log n) mode.
- [`complex`](../src/numeric/complex.rs): Complex type with arithmetic, conjugate, polar form, exp and checked division; O(1) per operation.
- [`determinant`](../src/numeric/determinant.rs): Determinant by Gaussian elimination with partial pivoting in O(n^3), plus an exact Bareiss variant for integer matrices.
- [`euler_method`](../src/numeric/euler_method.rs): Forward Euler and Heun ODE solvers with fixed steps; first-order and second-order global error, O(steps) time.
- [`exponential_smoothing`](../src/numeric/exponential_smoothing.rs): Simple exponential smoothing with factor alpha in (0, 1], one pass and O(1) state per stream.
- [`fft`](../src/numeric/fft.rs): Radix-2 Cooley-Tukey transform and its inverse over complex samples; O(n log n) time.
- [`gaussian_elimination`](../src/numeric/gaussian_elimination.rs): Solves dense linear systems by forward elimination with partial pivoting and back substitution; O(n^3) time, O(n^2) space.
- [`histogram`](../src/numeric/histogram.rs): Counts values into equal-width bins over the data range or a fixed range; O(n + bins) time.
- [`horner`](../src/numeric/horner.rs): Evaluates a polynomial with n multiplications by nesting the coefficients, plus a combined value-and-derivative pass; O(n) time, O(1) space.
- [`kahan_summation`](../src/numeric/kahan_summation.rs): Compensated floating-point summation with Neumaier's rule, keeping error nearly independent of n; O(n) time.
- [`lagrange_interpolation`](../src/numeric/lagrange_interpolation.rs): Builds the unique polynomial through n points; O(n^2) setup with barycentric weights, then O(n) per evaluation.
- [`lcg`](../src/numeric/lcg.rs): 64-bit LCG with MMIX constants returning raw u64, unit floats and unbiased bounded integers; O(1) per value.
- [`linear_regression`](../src/numeric/linear_regression.rs): Ordinary least squares straight-line fit with centred sums and an R-squared measure; O(n) time, O(1) space.
- [`lu_decomposition`](../src/numeric/lu_decomposition.rs): Factorises a square matrix as P*A = L*U with partial pivoting; O(n^3) once, then O(n^2) per solve.
- [`matrix_inverse`](../src/numeric/matrix_inverse.rs): Inverts a square matrix by Gauss-Jordan elimination on [A | I] with partial pivoting; O(n^3) time, O(n^2) space.
- [`matrix`](../src/numeric/matrix.rs): Dense row-major matrix type with shape-checked multiplication, transpose and fast exponentiation; O(m k n) per product, O(log e) products for a power.
- [`min_max_normalize`](../src/numeric/min_max_normalize.rs): Linearly rescales values so the minimum maps to 0 and the maximum to 1, or to any target range; O(n) time.
- [`monte_carlo_pi`](../src/numeric/monte_carlo_pi.rs): Estimates pi from the fraction of random points in the unit square that fall inside the quarter circle; O(n) samples, error about 1/sqrt(n).
- [`moving_average`](../src/numeric/moving_average.rs): Mean of each full window of a series, computed with a rolling sum in O(n) time.
- [`newton_raphson`](../src/numeric/newton_raphson.rs): Finds a root of a differentiable function by following tangent lines; quadratic convergence near simple roots, O(k) evaluations.
- [`pearson_correlation`](../src/numeric/pearson_correlation.rs): Linear correlation coefficient of two series in [-1, 1], plus Spearman rank correlation; O(n) time.
- [`percentile`](../src/numeric/percentile.rs): Percentiles and quartiles with linear interpolation between ranked samples; O(n log n) time.
- [`power_iteration`](../src/numeric/power_iteration.rs): Finds the eigenvalue of largest magnitude and its eigenvector by repeated multiplication; O(n^2) per step.
- [`runge_kutta`](../src/numeric/runge_kutta.rs): Classical fourth-order Runge-Kutta solver for scalar ODEs with fixed step; O(h^4) global error, four slope evaluations per step.
- [`secant`](../src/numeric/secant.rs): Derivative-free root finder that replaces Newton's slope with a secant through the last two iterates; superlinear convergence, O(k) evaluations.
- [`simpson`](../src/numeric/simpson.rs): Numerical integration with parabolic panels; exact for cubics, O(h^4) error, O(n) evaluations plus an adaptive variant.
- [`trapezoidal`](../src/numeric/trapezoidal.rs): Numerical integration by joining samples with straight chords; O(h^2) error, O(n) evaluations.
- [`variance`](../src/numeric/variance.rs): Population and sample variance computed in one pass with Welford's update, O(n) time and O(1) space.
- [`xorshift`](../src/numeric/xorshift.rs): 64-bit xorshift PRNG with shifts (13, 7, 17), full period 2^64 - 1 and O(1) per value.

## dp

- [`boolean_parenthesization`](../src/dp/boolean_parenthesization.rs): Counts groupings of a T/F expression with &, | and ^ that evaluate to true via an interval DP, O(n^3) time and O(n^2) space.
- [`box_stacking`](../src/dp/box_stacking.rs): Tallest stack of rotatable boxes via orientation sorting and a longest-chain DP, O(k^2) time for k orientations and O(k) space.
- [`burst_balloons`](../src/dp/burst_balloons.rs): Maximum coins from bursting balloons using interval DP over the last balloon burst, O(n^3) time and O(n^2) space.
- [`climbing_stairs`](../src/dp/climbing_stairs.rs): Counts the ways to climb n stairs taking one or two steps at a time, O(n) time and O(1) space, with a checked variant for large n.
- [`coin_change_min`](../src/dp/coin_change_min.rs): Fewest coins that sum to an amount, with None when impossible; O(n * amount) time and O(amount) space.
- [`coin_change_ways`](../src/dp/coin_change_ways.rs): Counts the distinct multisets of coins summing to an amount; O(n * amount) time and O(amount) space.
- [`decode_ways`](../src/dp/decode_ways.rs): Counts letter decodings of a digit string with a Fibonacci-like prefix recurrence, O(n) time and O(1) space after refinement.
- [`egg_drop`](../src/dp/egg_drop.rs): Fewest worst-case drops to find the critical floor with a given number of eggs; O(t * e) with a binomial bound.
- [`fibonacci_memo`](../src/dp/fibonacci_memo.rs): Fibonacci numbers from a reusable memo table with overflow detection; O(n) time for the first lookup, O(1) afterwards.
- [`house_robber`](../src/dp/house_robber.rs): Maximum total from non-adjacent values on a line in O(n) time and O(1) space, with a circular variant for houses in a ring.
- [`interleaving_strings`](../src/dp/interleaving_strings.rs): Checks whether a string is an order-preserving interleaving of two others via a prefix DP, O(m*n) time and O(min(m, n)) space.
- [`kadane`](../src/dp/kadane.rs): Finds the maximum sum over non-empty contiguous subarrays in one pass, O(n) time and O(1) space.
- [`knapsack_01`](../src/dp/knapsack_01.rs): Maximum value of items chosen at most once each under a weight capacity; O(n * W) time and O(W) space.
- [`longest_bitonic_subsequence`](../src/dp/longest_bitonic_subsequence.rs): Longest subsequence that strictly rises then falls, via rising and falling run tables, O(n^2) time and O(n) space.
- [`longest_common_subsequence`](../src/dp/longest_common_subsequence.rs): Length and one witness of the longest subsequence shared by two sequences; O(n * m) time, O(n * m) table with O(min(n, m)) length-only space.
- [`longest_increasing_subsequence`](../src/dp/longest_increasing_subsequence.rs): Longest strictly increasing subsequence with one witness; O(n^2) table DP, refined to O(n log n) patience sorting.
- [`longest_palindromic_subsequence`](../src/dp/longest_palindromic_subsequence.rs): Length of the longest subsequence that reads the same both ways, O(n^2) time and O(n) space over any equality-comparable items.
- [`matrix_chain`](../src/dp/matrix_chain.rs): Minimum scalar multiplications to multiply a chain of matrices, with the optimal parenthesization; O(n^3) time and O(n^2) space.
- [`max_product_subarray`](../src/dp/max_product_subarray.rs): Finds the largest product over non-empty contiguous subarrays by tracking both the largest and smallest product ending at each position, O(n) time and O(1) space.
- [`maximal_square`](../src/dp/maximal_square.rs): Area of the largest all-true square in a boolean grid via a bottom-right side DP, O(rows * cols) time and O(cols) space.
- [`min_path_sum`](../src/dp/min_path_sum.rs): Cheapest right-and-down path through a cost grid, returning None for empty or ragged grids; O(rows * cols) time and O(cols) space.
- [`optimal_bst`](../src/dp/optimal_bst.rs): Minimum expected search cost of a BST over weighted sorted keys via interval DP, O(n^2) time with Knuth's bound and O(n^2) space.
- [`palindrome_partitioning`](../src/dp/palindrome_partitioning.rs): Minimum cuts to split a sequence into palindromes via a palindrome table and prefix DP, O(n^2) time and space.
- [`partition_equal_subset`](../src/dp/partition_equal_subset.rs): Decides whether a multiset of non-negative integers splits into two equal-sum halves, O(n * total) time and O(total) space.
- [`rod_cutting`](../src/dp/rod_cutting.rs): Maximum revenue from cutting a rod into priced pieces; O(n^2) time and O(n) space.
- [`subset_sum`](../src/dp/subset_sum.rs): Decides whether some subset of non-negative integers hits a target, O(n * target) time with an O(target) decision table.
- [`unbounded_knapsack`](../src/dp/unbounded_knapsack.rs): Maximum value from unlimited copies of weighted items under a capacity; O(n * W) time and O(W) space.
- [`unique_paths`](../src/dp/unique_paths.rs): Counts right-and-down routes across a grid, optionally avoiding blocked cells, in O(rows * cols) time and O(cols) space.
- [`weighted_job_scheduling`](../src/dp/weighted_job_scheduling.rs): Maximum-weight set of non-overlapping intervals via finish-time sorting, binary search and DP, O(n log n) time and O(n) space.
- [`word_break`](../src/dp/word_break.rs): Checks whether a string splits into dictionary words and recovers a split, O(n^2) substring checks with hashed lookups.

## collections

- [`arena_linked_list`](../src/collections/arena_linked_list.rs): Doubly linked list whose nodes live in a Vec and link by index, with a free list for slot reuse, O(1) push and pop at both ends and no unsafe code.
- [`avl_tree`](../src/collections/avl_tree.rs): Self-balancing ordered map where every node's subtree heights differ by at most one, giving O(log n) insert, get and remove.
- [`binary_heap`](../src/collections/binary_heap.rs): Array-backed max-heap with O(log n) push and pop, O(1) peek and O(n) construction from a vector.
- [`binary_search_tree`](../src/collections/binary_search_tree.rs): Unbalanced ordered map from keys to values built on boxed nodes, with O(h) insert, get and remove where h is the tree height.
- [`bloom_filter`](../src/collections/bloom_filter.rs): Probabilistic set with no false negatives, O(k) insert and lookup, and m bits of space.
- [`chained_hash_map`](../src/collections/chained_hash_map.rs): Hash map with separate chaining in Vec buckets, doubling when chains average above two; O(1) expected operations.
- [`circular_buffer`](../src/collections/circular_buffer.rs): Fixed-capacity ring buffer that overwrites its oldest element when full, with O(1) push and pop at both ends of the logical queue.
- [`count_min_sketch`](../src/collections/count_min_sketch.rs): Fixed-size probabilistic frequency table; O(depth) per add and estimate, and it never undercounts.
- [`deque`](../src/collections/deque.rs): Growable ring-buffer deque with amortised O(1) push and pop at both ends and O(1) indexed access.
- [`fenwick_tree`](../src/collections/fenwick_tree.rs): Binary indexed tree over i64 with O(log n) point add and prefix sums, built in O(n) from a slice.
- [`indexed_priority_queue`](../src/collections/indexed_priority_queue.rs): Min-priority queue over keys 0..capacity with O(log n) insert and pop, O(1) membership checks and O(log n) priority updates.
- [`interval_set`](../src/collections/interval_set.rs): Set of integers kept as sorted, merged half-open ranges with O(log r) lookup and O(r) updates.
- [`kd_tree`](../src/collections/kd_tree.rs): Static 2-D k-d tree with median splits; O(n log n) build and O(log n) typical nearest-neighbour queries.
- [`lazy_segment_tree`](../src/collections/lazy_segment_tree.rs): Segment tree over i64 with range add and range sum via lazy propagation, O(log n) per operation.
- [`lfu_cache`](../src/collections/lfu_cache.rs): Least-frequently-used cache with frequency buckets, O(1) expected get and put, LRU ties.
- [`lru_cache`](../src/collections/lru_cache.rs): Least-recently-used cache on an index-linked list with O(1) expected get, put and eviction.
- [`min_stack`](../src/collections/min_stack.rs): Last-in, first-out stack that reports its minimum in O(1) using a stack of running-minimum positions.
- [`monotonic_queue`](../src/collections/monotonic_queue.rs): FIFO window with amortised O(1) push and pop, O(1) max and min, and O(n) sliding window extremes.
- [`open_addressing_map`](../src/collections/open_addressing_map.rs): Hash map with linear probing and tombstones over a Vec of slots, O(1) expected operations.
- [`persistent_stack`](../src/collections/persistent_stack.rs): Immutable LIFO stack of shared Rc nodes with O(1) push, pop and peek; old versions stay valid.
- [`segment_tree`](../src/collections/segment_tree.rs): Bottom-up segment tree over any associative combine, O(log n) point update and range query.
- [`singly_linked_list`](../src/collections/singly_linked_list.rs): Owning singly linked list built from Option<Box<Node>>, with O(1) push and pop at the front, O(n) push at the back and iterative drop.
- [`skip_list`](../src/collections/skip_list.rs): Ordered map built on a randomised multi-level linked list, O(log n) expected get, insert and remove.
- [`sorted_vec_set`](../src/collections/sorted_vec_set.rs): Ordered set of unique values kept in a sorted Vec, with O(log n) lookup, O(n) insert and remove, and linear set operations.
- [`sparse_table`](../src/collections/sparse_table.rs): Static range-minimum table: O(n log n) build and O(1) queries over half-open ranges.
- [`sparse_vector`](../src/collections/sparse_vector.rs): Dimension-sized i64 vector that stores only non-zero entries; O(log nnz) get and set, O(nnz) add and dot.
- [`stack`](../src/collections/stack.rs): Last-in, first-out stack backed by a Vec with O(1) push, pop and peek.
- [`treap`](../src/collections/treap.rs): Randomised balanced ordered map: a binary search tree on keys that is a max-heap on random priorities, giving expected O(log n) insert, get and remove.
- [`two_stack_queue`](../src/collections/two_stack_queue.rs): First-in, first-out queue built from two stacks, with amortised O(1) enqueue and dequeue.
- [`union_find`](../src/collections/union_find.rs): Disjoint-set forest with path halving and union by size, near-constant O(alpha(n)) amortised find and union.
