package com.ricemath.optimsmall;

import java.util.ArrayList;
import java.util.List;
import java.util.concurrent.atomic.AtomicInteger;

/** Calls the library from 4 threads at the same time and compares each result with one thread. */
public final class ThreadsTest {
    private ThreadsTest() {
    }

    public static void main(String[] args) throws InterruptedException {
        OptimSmall.Options o = OptimSmall.optionsDefault();
        double want = OptimSmall.golden(x -> (x - 2) * (x - 2), 0.0, 5.0, o).x();
        AtomicInteger bad = new AtomicInteger();
        List<Thread> threads = new ArrayList<>();
        for (int t = 0; t < 4; t++) {
            Thread th = new Thread(() -> {
                for (int i = 0; i < 200; i++) {
                    try {
                        if (OptimSmall.golden(x -> (x - 2) * (x - 2), 0.0, 5.0, o).x() != want) {
                            bad.incrementAndGet();
                        }
                    } catch (RuntimeException e) {
                        bad.incrementAndGet();
                    }
                }
            });
            threads.add(th);
            th.start();
        }
        for (Thread th : threads) {
            th.join();
        }
        if (bad.get() != 0) {
            System.out.println("FAIL: " + bad.get() + " calls differ");
            System.exit(1);
        }
        System.out.println("threads ok");
    }
}
