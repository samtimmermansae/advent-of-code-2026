def format_input(text_file):
    formatted_ids = []
    f = open(text_file, "r")
    
    for x in f:
        x = x.strip()
        formatted_ids.append(int(x))
    
    return formatted_ids