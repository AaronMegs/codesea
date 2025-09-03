package main

import (
	"fmt"
	"math"
)

// Calculator 计算器结构
type Calculator struct {
	Memory float64
}

// Add 加法
func (c *Calculator) Add(a, b float64) float64 {
	result := a + b
	c.Memory = result
	return result
}

// Multiply 乘法
func (c *Calculator) Multiply(a, b float64) float64 {
	result := a * b
	c.Memory = result
	return result
}

// Sqrt 平方根
func (c *Calculator) Sqrt(x float64) float64 {
	result := math.Sqrt(x)
	c.Memory = result
	return result
}

func main() {
	calc := &Calculator{}

	fmt.Printf("2 + 3 = %.2f\n", calc.Add(2, 3))
	fmt.Printf("4 * 5 = %.2f\n", calc.Multiply(4, 5))
	fmt.Printf("sqrt(16) = %.2f\n", calc.Sqrt(16))
	fmt.Printf("Memory: %.2f\n", calc.Memory)
}
