use std::collections::HashSet;

#[test]
fn limits_default_within_bounds_and_names_unique() {
    let mut names = HashSet::new();
    for limit in tetera_admin::limits::LIMITS.iter() {
        assert!(
            limit.min <= limit.default,
            "limit `{}` has min ({}) greater than default ({})",
            limit.name, limit.min, limit.default
        );
        assert!(
            limit.default <= limit.max,
            "limit `{}` has default ({}) greater than max ({})",
            limit.name, limit.default, limit.max
        );
        assert!(names.insert(limit.name), "duplicate limit name: {}", limit.name);
    }
}
