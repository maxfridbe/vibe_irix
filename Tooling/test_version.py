import unittest
from datetime import date
from version import bump, formats, parse

class VersionTests(unittest.TestCase):
    def test_migration(self):
        self.assertEqual(bump("0.1.2", date(2026,9,12)), ("v26.0912.00", "26.9.12+rev.0", 26091200))
    def test_same_day(self):
        self.assertEqual(bump("v26.0912.09", date(2026,9,12))[0], "v26.0912.10")
    def test_new_day_and_year(self):
        self.assertEqual(bump("v26.1231.99", date(2027,1,1)), ("v27.0101.00", "27.1.1+rev.0", 27010100))
    def test_no_revision_overflow(self):
        with self.assertRaises(ValueError):
            bump("v26.0912.99", date(2026,9,12))
    def test_no_backward_date(self):
        with self.assertRaises(ValueError):
            bump("v26.0912.00", date(2026,9,11))
    def test_date_and_format_validation(self):
        for invalid in ["v26.0230.00", "v26.912.00", "v26.0912.0", "garbage"]:
            with self.assertRaises(ValueError):
                parse(invalid)
        self.assertEqual(formats(*parse("v28.0229.01"))[1], "28.2.29+rev.1")

if __name__ == "__main__":
    unittest.main()
