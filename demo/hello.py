#!/usr/bin/env python3
"""
Hello World 演示程序
这个文件展示了基本的 Python 语法
"""


def greet(name: str) -> str:
    """返回问候语"""
    return f"Hello, {name}!"


def main():
    """主函数"""
    names = ["World", "Python", "Rust", "GitHub"]

    for name in names:
        print(greet(name))

    # 计算一些数字
    numbers = [1, 2, 3, 4, 5]
    total = sum(numbers)
    print(f"Sum of {numbers} is {total}")


if __name__ == "__main__":
    main()
