"""Make a stack class, make it have no limit to how much we can add."""


class Stack:
    def __init__(self) -> None:
        self.storage: list = []

    def push(self, value):
        self.storage.append(value)

        print(f"{value} pushed in storage")

    def pop(self):
        if not self.storage:
            print("Storage is empty.\n")
            return

        print(f"Popped value : {self.storage.pop()}")

    def traverse(self):
        if not self.storage:
            print("Nothing to traverse here.\n")
            return
        for i in self.storage:
            print(f"{i} ")
        print("\n")

    def peek(self):
        if not self.storage:
            print("The stack is empty. Nothing to print\n")
            return
        print(f"The value at the top is : {self.storage[-1]}")

    def __str__(self) -> str:
        return f"Stack has : {self.storage}"

    def __repr__(self) -> str:
        return f'Stack=(storage="{self.storage}")'


def main():
    stack = Stack()

    stack.pop()
    stack.traverse()
    stack.peek()
    print("Pushing some value :")
    stack.push(10)
    stack.push(12)
    stack.push(14)
    stack.push(16)

    stack.traverse()

    stack.pop()

    stack.peek()

    stack.traverse()

    print(stack)
    print(repr(stack))


if __name__ == "__main__":
    main()
