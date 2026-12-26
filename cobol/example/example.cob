IDENTIFICATION DIVISION.
PROGRAM-ID. EXAMPLE.
DATA DIVISION.
WORKING-STORAGE SECTION.
COPY "geotech-const.cpy".
COPY "geotech-structs.cpy".
COPY "geotech-args.cpy".
01 POROSITY COMP-2 VALUE 0.25.
01 BAD-POROSITY COMP-2 VALUE 2.0.
01 SG COMP-2 VALUE 2.65.
01 VOID-RATIO COMP-2 VALUE 0.6.
01 WATER-WEIGHT COMP-2 VALUE 9810.0.
01 KEY-TEXT PIC X(17) VALUE "unit_weight_water".
01 KEY-LEN PIC 9(18) COMP-5 VALUE 17.
01 SHOWN PIC Z(5)9.999999.
01 SHOWN-SD PIC Z(5)9.999999.
PROCEDURE DIVISION.
MAIN.
*> A plain call: the void ratio of a soil with a porosity of 0.25.
    CALL "rm_geotech_void_ratio_from_porosity" USING
        BY VALUE POROSITY BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    MOVE GT-OUT TO SHOWN
    DISPLAY "void ratio: " FUNCTION TRIM(SHOWN)
*> The same call with an uncertainty: a measured number has a value and a standard deviation.
    MOVE POROSITY TO GT-MEASURED-VALUE
    MOVE 0.01 TO GT-MEASURED-STD-DEV
    CALL "rm_geotech_cobol_void_ratio_from_porosity_u" USING
        BY REFERENCE GT-MEASURED BY REFERENCE GT-UNCERTAIN BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    MOVE GT-UNCERTAIN-VALUE TO SHOWN
    MOVE GT-UNCERTAIN-STD-DEV TO SHOWN-SD
    DISPLAY "void ratio: " FUNCTION TRIM(SHOWN) " +- " FUNCTION TRIM(SHOWN-SD)
*> A setting: change the unit weight of water, then give the settings to the call.
    CALL "rm_geotech_settings_default" USING
        BY REFERENCE GT-SETTINGS-BUF BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    CALL "rm_geotech_settings_set" USING
        BY REFERENCE GT-SETTINGS-BUF BY REFERENCE KEY-TEXT BY VALUE KEY-LEN
        BY VALUE WATER-WEIGHT BY VALUE GT-ZERO BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    CALL "rm_geotech_unit_weight_dry_with" USING
        BY REFERENCE GT-SETTINGS-BUF BY VALUE SG BY VALUE VOID-RATIO
        BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    MOVE GT-OUT TO SHOWN
    DISPLAY "dry unit weight with another setting, N/m3: " FUNCTION TRIM(SHOWN)
*> An error: a porosity of 2 is not possible. The status is not zero and the detail has a text.
    CALL "rm_geotech_void_ratio_from_porosity" USING
        BY VALUE BAD-POROSITY BY REFERENCE GT-OUT BY REFERENCE GT-DETAIL
        RETURNING GT-STATUS
    END-CALL
    DISPLAY "status: " GT-STATUS
    DISPLAY FUNCTION TRIM(GT-DETAIL-ARGUMENT) ": " FUNCTION TRIM(GT-DETAIL-REASON)
    STOP RUN.
