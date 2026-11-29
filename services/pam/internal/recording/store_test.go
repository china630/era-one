package recording

import (
	"errors"
	"testing"
)

func TestStartVideoUnsupported(t *testing.T) {
	if err := StartVideo("sess-1"); !errors.Is(err, ErrVideoUnsupported) {
		t.Fatalf("want ErrVideoUnsupported, got %v", err)
	}
}

func TestMetadataRoundTrip(t *testing.T) {
	s := NewStore(t.TempDir())
	s.Add("s1", "connect", "host")
	art, err := s.Finalize("s1")
	if err != nil {
		t.Fatal(err)
	}
	if art.Events != 1 || art.SHA256 == "" {
		t.Fatalf("artifact %+v", art)
	}
}
