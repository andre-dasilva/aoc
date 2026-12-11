import sys
from pathlib import Path


def read_file(file_name: str) -> list[int]:
    with Path(file_name).open() as f:
        return [int(f.replace("\n", "")) for f in f]


def main():
    try:
        file_name = sys.argv[1]
    except IndexError:
        print("Pass a filename as argument")
        sys.exit(-1)

    ids = read_file(file_name)

    most_common = {}
    for id in ids:
        if id in most_common:
            most_common[id] += 1
        else:
            most_common[id] = 0

    # For part 1 its -v[1] => most common, and for part 2 v[1] => least common
    sorted_common = sorted(most_common.items(), key=lambda v: -v[1])
    top_3 = sorted_common[:3]

    result = 1
    for value, _ in top_3:
        result *= value

    print(result)


main()
