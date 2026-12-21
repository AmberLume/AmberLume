use metric_store::{MetricNode, MetricStore};
use resource_backends::{Allocation, RangeAllocator, RangeAllocatorError};

fn metrics(allocator: &RangeAllocator) -> Vec<MetricNode> {
    let mut metric_store = MetricStore::create("allocator");

    {
        let mut metric_scope = metric_store.open_scope();

        allocator.write_metrics(&mut metric_scope);
    }

    let mut snapshot = metric_store.take_snapshot();

    match snapshot.nodes.remove(0) {
        MetricNode::Container { children, .. } => children,
        _ => panic!("A closed scope is a container"),
    }
}

fn count(metrics: &[MetricNode], wanted: &str) -> u32 {
    metrics
        .iter()
        .find_map(|node| match node {
            MetricNode::Count { name, value } if name == wanted => Some(*value),
            _ => None,
        })
        .unwrap_or_else(|| panic!("The allocator wrote no count '{wanted}'"))
}

#[test]
fn allocations_follow_one_another_from_the_base() {
    let allocator = RangeAllocator::create(1000, 100);

    assert_eq!(allocator.allocate(10), Ok(Allocation { offset: 1000, size: 10 }));
    assert_eq!(allocator.allocate(20), Ok(Allocation { offset: 1010, size: 20 }));
}

#[test]
fn allocation_fails_when_no_free_range_is_large_enough() {
    let allocator = RangeAllocator::create(0, 30);

    let first = allocator.allocate(10).unwrap();
    let _second = allocator.allocate(10).unwrap();
    let _third = allocator.allocate(10).unwrap();

    assert_eq!(allocator.allocate(1), Err(RangeAllocatorError::OutOfSpace));

    allocator.release(first);

    assert_eq!(allocator.allocate(11), Err(RangeAllocatorError::OutOfSpace));
    assert_eq!(allocator.allocate(10), Ok(first));
}

#[test]
fn released_neighbours_merge_into_one_range() {
    let allocator = RangeAllocator::create(0, 30);

    let first = allocator.allocate(10).unwrap();
    let second = allocator.allocate(10).unwrap();
    let third = allocator.allocate(10).unwrap();

    allocator.release(first);
    allocator.release(third);
    allocator.release(second);

    assert_eq!(allocator.allocate(30), Ok(Allocation { offset: 0, size: 30 }));
}

#[test]
fn empty_size_is_not_allocated() {
    let allocator = RangeAllocator::create(0, 30);

    assert_eq!(allocator.allocate(0), Err(RangeAllocatorError::ZeroSize));
    assert_eq!(allocator.allocate(30), Ok(Allocation { offset: 0, size: 30 }));
}

#[test]
fn a_new_allocator_writes_its_capacity_whatever_the_base_nothing_used_and_all_of_it_free() {
    let allocator = RangeAllocator::create(1000, 100);

    let metrics = metrics(&allocator);

    assert!(matches!(
        metrics.as_slice(),
        [
            MetricNode::Count { name: capacity, value: 100 },
            MetricNode::Count { name: used, value: 0 },
            MetricNode::Count { name: largest_free, value: 100 },
        ] if capacity == "capacity" && used == "used" && largest_free == "largest free"
    ));
}

#[test]
fn allocated_sizes_are_written_as_used() {
    let allocator = RangeAllocator::create(1000, 100);

    let _first = allocator.allocate(10).unwrap();
    let _second = allocator.allocate(20).unwrap();

    let metrics = metrics(&allocator);

    assert_eq!(count(&metrics, "capacity"), 100);
    assert_eq!(count(&metrics, "used"), 30);
    assert_eq!(count(&metrics, "largest free"), 70);
}

#[test]
fn largest_free_is_the_biggest_of_the_ranges_left_between_allocations() {
    let allocator = RangeAllocator::create(0, 100);

    let _first = allocator.allocate(10).unwrap();
    let second = allocator.allocate(50).unwrap();
    let _third = allocator.allocate(10).unwrap();

    allocator.release(second);

    let metrics = metrics(&allocator);

    assert_eq!(count(&metrics, "used"), 20);
    assert_eq!(count(&metrics, "largest free"), 50);
}

#[test]
fn a_full_allocator_writes_no_free_range() {
    let allocator = RangeAllocator::create(0, 30);

    let _all = allocator.allocate(30).unwrap();

    let metrics = metrics(&allocator);

    assert_eq!(count(&metrics, "used"), 30);
    assert_eq!(count(&metrics, "largest free"), 0);
}
