// Package fixture reads the shared tab-separated oracle tables.
package fixture

import (
	"bufio"
	"fmt"
	"os"
	"strconv"
	"strings"
)

// Table holds the header and data fields without changing their spelling.
type Table struct {
	Columns []string
	Rows    [][]string
}

// Read skips comment lines and rejects missing headers and inconsistent row widths.
func Read(path string) (*Table, error) {
	data, err := os.ReadFile(path) //nolint:gosec // Callers choose the oracle table path; this is not a service input.
	if err != nil {
		return nil, fmt.Errorf("read fixtures: %w", err)
	}
	table := &Table{}
	scanner := bufio.NewScanner(strings.NewReader(string(data)))
	scanner.Buffer(make([]byte, 4096), len(data)+1)
	for scanner.Scan() {
		line := scanner.Text()
		if strings.HasPrefix(line, "#") {
			continue
		}
		fields := strings.Split(line, "\t")
		if table.Columns == nil {
			table.Columns = fields
			continue
		}
		if len(fields) != len(table.Columns) {
			return nil, fmt.Errorf("fixture row has %d fields, want %d", len(fields), len(table.Columns))
		}
		table.Rows = append(table.Rows, fields)
	}
	if err := scanner.Err(); err != nil {
		return nil, fmt.Errorf("scan fixtures: %w", err)
	}
	if table.Columns == nil {
		return nil, fmt.Errorf("fixture header is missing")
	}
	return table, nil
}

// Col returns the column index, or -1 when absent.
func (t *Table) Col(name string) int {
	for i, column := range t.Columns {
		if column == name {
			return i
		}
	}
	return -1
}

// Float parses a number; a dash means no value.
func Float(field string) (v float64, ok bool, err error) {
	if field == "-" {
		return 0, false, nil
	}
	v, err = strconv.ParseFloat(field, 64)
	if err != nil {
		return 0, false, fmt.Errorf("fixture number: %w", err)
	}
	return v, true, nil
}

// Floats parses a separated list; a dash means no list.
func Floats(field, sep string) ([]float64, error) {
	if field == "-" {
		return nil, nil
	}
	fields := strings.Split(field, sep)
	values := make([]float64, len(fields))
	for i, part := range fields {
		value, ok, err := Float(part)
		if err != nil {
			return nil, err
		}
		if !ok {
			return nil, fmt.Errorf("missing number within fixture list")
		}
		values[i] = value
	}
	return values, nil
}
