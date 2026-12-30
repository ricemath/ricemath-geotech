<?php

declare(strict_types=1);

// Load the package without Composer: require this file.
foreach (['ErrorKind', 'GeotechException', 'Measured', 'Uncertain', 'Propagated', 'Results', 'Native', 'Geotech'] as $name) {
    require_once __DIR__ . "/$name.php";
}
