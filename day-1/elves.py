from helpers.helper import format_input
from collections import Counter


ids = format_input("list.txt")
print(Counter(ids).most_common()[-3:])