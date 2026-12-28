<?php
declare(strict_types=1);

namespace RiceMath\OptimSmall;

/** The kind of an error. Values 0 to 7 are the kinds of the C library. */
enum ErrorKind: int
{
    case Ok = 0;
    case InvalidInput = 1;
    case NonFiniteValue = 2;
    case IterationLimit = 3;
    case NotPositiveDefinite = 4;
    case NullPointer = 5;
    case Panic = 6;
    case UnknownError = 7;
    /** The C library could not be loaded. */
    case Library = 8;
}
