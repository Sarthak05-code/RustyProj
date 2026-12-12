def synthesize(name) -> str:
    """Checks if the name is empty or not."""
    if name or name is not None:
        """If not empty, we take the number of char"""
        length = len(name)

        """If name size 8 or above, name is valid."""
        if length >= 8:
            return f"Name : <<{name}>> valid"
        else:
            return "Not valid , needs 8 characters minimum"
    else:
        return f"Invalid Name `{name}`"


def main():
    name = input("Enter your name: ")

    if name == "Sarthak":
        print(f"Hello {name}")
    else:
        print("Hello unknown user")
    answer = synthesize(name)
    print(f"{answer}")
    admin_name = "Sarthak"

    """ Checks if the user is the admin or not. """
    if name == admin_name:
        print(f"Hello, Master {name}")


if __name__ == "__main__":
    main()
