package proxy

import "fmt"

// MaxEWSBodyBytes — Outlook/Exchange typical attachment ceiling (100 MiB lab boundary).
const MaxEWSBodyBytes = 100 * 1024 * 1024

func checkBodySize(n int64) error {
	if n > MaxEWSBodyBytes {
		return fmt.Errorf("request body exceeds %d bytes", MaxEWSBodyBytes)
	}
	return nil
}
