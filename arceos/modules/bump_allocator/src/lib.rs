// #![no_std]

// use allocator::{BaseAllocator, ByteAllocator, PageAllocator};

// /// Early memory allocator
// /// Use it before formal bytes-allocator and pages-allocator can work!
// /// This is a double-end memory range:
// /// - Alloc bytes forward
// /// - Alloc pages backward
// ///
// /// [ bytes-used | avail-area | pages-used ]
// /// |            | -->    <-- |            |
// /// start       b_pos        p_pos       end
// ///
// /// For bytes area, 'count' records number of allocations.
// /// When it goes down to ZERO, free bytes-used area.
// /// For pages area, it will never be freed!
// ///
// pub struct EarlyAllocator<const SIZE: usize> {}

// impl<const SIZE: usize> EarlyAllocator<SIZE> {
//     pub const fn new() -> Self {
//         Self {}
//     }
// }

// impl<const SIZE: usize> BaseAllocator for EarlyAllocator<SIZE> {
//     fn init(&mut self, start: usize, size: usize) {
//         todo!()
//     }

//     fn add_memory(&mut self, start: usize, size: usize) -> allocator::AllocResult {
//         todo!()
//     }
// }

// impl<const SIZE: usize> ByteAllocator for EarlyAllocator<SIZE> {
//     fn alloc(
//         &mut self,
//         layout: core::alloc::Layout,
//     ) -> allocator::AllocResult<core::ptr::NonNull<u8>> {
//         todo!()
//     }

//     fn dealloc(&mut self, pos: core::ptr::NonNull<u8>, layout: core::alloc::Layout) {
//         todo!()
//     }

//     fn total_bytes(&self) -> usize {
//         todo!()
//     }

//     fn used_bytes(&self) -> usize {
//         todo!()
//     }

//     fn available_bytes(&self) -> usize {
//         todo!()
//     }
// }

// impl<const SIZE: usize> PageAllocator for EarlyAllocator<SIZE> {
//     const PAGE_SIZE: usize = SIZE;

//     fn alloc_pages(
//         &mut self,
//         num_pages: usize,
//         align_pow2: usize,
//     ) -> allocator::AllocResult<usize> {
//         todo!()
//     }

//     fn dealloc_pages(&mut self, pos: usize, num_pages: usize) {
//         todo!()
//     }

//     fn total_pages(&self) -> usize {
//         todo!()
//     }

//     fn used_pages(&self) -> usize {
//         todo!()
//     }

//     fn available_pages(&self) -> usize {
//         todo!()
//     }
// }

#![no_std]

use allocator::{BaseAllocator, ByteAllocator, PageAllocator, AllocError};

pub struct EarlyAllocator<const PAGE_SIZE: usize> {
    start: usize,
    end: usize,
    b_pos: usize,
    p_pos: usize,
    byte_alloc_count: usize,
}

impl<const PAGE_SIZE: usize> EarlyAllocator<PAGE_SIZE> {
    pub const fn new() -> Self {
        Self {
            start: 0,
            end: 0,
            b_pos: 0,
            p_pos: 0,
            byte_alloc_count: 0,
        }
    }
}

impl<const PAGE_SIZE: usize> BaseAllocator for EarlyAllocator<PAGE_SIZE> {
    fn init(&mut self, start: usize, size: usize) {
        let end = start + size;
        self.start = start;
        self.end = end;
        self.b_pos = start;
        self.p_pos = end;
        self.byte_alloc_count = 0;
    }

    fn add_memory(&mut self, _start: usize, _size: usize) -> Result<(), AllocError> {
        Err(AllocError::InvalidParam)
    }
}

impl<const PAGE_SIZE: usize> ByteAllocator for EarlyAllocator<PAGE_SIZE> {
    fn alloc(
        &mut self,
        layout: core::alloc::Layout,
    ) -> Result<core::ptr::NonNull<u8>, AllocError> {
        let align = layout.align();
        if !align.is_power_of_two() {
            return Err(AllocError::InvalidParam);
        }
        let aligned_b_pos = (self.b_pos + align - 1) & !(align - 1);
        let needed_end = aligned_b_pos + layout.size();

        if needed_end > self.p_pos {
            return Err(AllocError::NoMemory);
        }

        self.b_pos = needed_end;
        self.byte_alloc_count += 1;

        let ptr = aligned_b_pos as *mut u8;
        Ok(unsafe { core::ptr::NonNull::new_unchecked(ptr) })
    }

    fn dealloc(&mut self, _pos: core::ptr::NonNull<u8>, _layout: core::alloc::Layout) {
        if self.byte_alloc_count > 0 {
            self.byte_alloc_count -= 1;
        }
    }

    fn total_bytes(&self) -> usize {
        self.end - self.start
    }

    fn used_bytes(&self) -> usize {
        self.b_pos - self.start
    }

    fn available_bytes(&self) -> usize {
        self.p_pos - self.b_pos
    }
}

impl<const PAGE_SIZE: usize> PageAllocator for EarlyAllocator<PAGE_SIZE> {
    const PAGE_SIZE: usize = PAGE_SIZE; // 关键：关联常量等于泛型参数

    fn alloc_pages(
        &mut self,
        num_pages: usize,
        align_pow2: usize,
    ) -> Result<usize, AllocError> {
        if num_pages == 0 {
            return Err(AllocError::InvalidParam);
        }

        let size = num_pages * Self::PAGE_SIZE;
        let align = 1usize << align_pow2;

        if align_pow2 >= usize::BITS as usize || !align.is_power_of_two() {
            return Err(AllocError::InvalidParam);
        }

        if size > self.p_pos - self.b_pos {
            return Err(AllocError::NoMemory);
        }

        let unaligned_start = self.p_pos - size;
        let aligned_start = unaligned_start & !(align - 1);

        if aligned_start < self.b_pos {
            return Err(AllocError::NoMemory);
        }

        self.p_pos = aligned_start;
        Ok(self.p_pos)
    }

    fn dealloc_pages(&mut self, _pos: usize, _num_pages: usize) {
        // Never freed
    }

    fn total_pages(&self) -> usize {
        (self.end - self.start) / Self::PAGE_SIZE
    }

    fn used_pages(&self) -> usize {
        (self.end - self.p_pos) / Self::PAGE_SIZE
    }

    fn available_pages(&self) -> usize {
        (self.p_pos - self.b_pos) / Self::PAGE_SIZE
    }
}