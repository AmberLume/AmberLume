use resource_backends::{Allocation, RangeAllocator, RangeAllocatorError};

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
