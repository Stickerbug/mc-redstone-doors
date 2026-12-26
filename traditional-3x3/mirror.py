def reflect(b):
    # Mirror about the vertical line through the middle of the passage.
    def swap(s):
        s = (
            s.replace("east", "__temp__")
            .replace("west", "east")
            .replace("__temp__", "west")
        )
        if "[" in s:
            name, props = s[:-1].split("[")
            s = name + "[" + ",".join(sorted(props.split(","))) + "]"
        return s

    return {(2 - x, y, z): swap(s) for (x, y, z), s in b.items()}
