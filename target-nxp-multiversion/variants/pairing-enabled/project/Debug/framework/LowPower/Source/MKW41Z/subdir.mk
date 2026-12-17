################################################################################
# Automatically-generated file. Do not edit!
################################################################################

# Add inputs and outputs from these tool invocations to the build variables 
C_SRCS += \
../framework/LowPower/Source/MKW41Z/PWR.c \
../framework/LowPower/Source/MKW41Z/PWRLib.c \
../framework/LowPower/Source/MKW41Z/PWR_BLE.c 

C_DEPS += \
./framework/LowPower/Source/MKW41Z/PWR.d \
./framework/LowPower/Source/MKW41Z/PWRLib.d \
./framework/LowPower/Source/MKW41Z/PWR_BLE.d 

OBJS += \
./framework/LowPower/Source/MKW41Z/PWR.o \
./framework/LowPower/Source/MKW41Z/PWRLib.o \
./framework/LowPower/Source/MKW41Z/PWR_BLE.o 


# Each subdirectory must supply rules for building sources it contributes
framework/LowPower/Source/MKW41Z/%.o: ../framework/LowPower/Source/MKW41Z/%.c framework/LowPower/Source/MKW41Z/subdir.mk
	@echo 'Building file: $<'
	@echo 'Invoking: MCU C Compiler'
	arm-none-eabi-gcc -std=gnu99 -D__REDLIB__ -DCPU_MKW41Z512VHT4 -DUSB_KW41 -DFREEDOM -DCPU_MKW41Z512VHT4_cm0plus -DSDK_DEBUGCONSOLE=1 -DCR_INTEGER_PRINTF -D__MCUXPRESSO -D__USE_CMSIS -DDEBUG -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/source" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/SerialManager/Source/I2C_Adapter" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/SerialManager/Source/SPI_Adapter" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/CMSIS" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/OSAbstraction/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/Flash/Internal" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/GPIO" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/Keyboard/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/LED/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/common" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/MemManager/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/Messaging/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/LowPower/Interface/MKW41Z" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/LowPower/Source/MKW41Z" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/Panic/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/RNG/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/NVM/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/NVM/Source" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/SerialManager/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/SerialManager/Source/UART_Adapter" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/TimersManager/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/TimersManager/Source" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/ModuleInfo" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/FunctionLib" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/Lists" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/SecLib" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/host/interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/source/common" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/host/config" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/controller/interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/hci_transport/interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/source/common/gatt_db/macros" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/source/common/gatt_db" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/profiles/battery" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/profiles/device_info" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/bluetooth/profiles/heart_rate" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/MWSCoexistence/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/drivers" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/DCDC/Interface" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/framework/XCVR/MKW41Z4" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/utilities" -I"/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/board" -O0 -fno-common -g -gdwarf-4 -Wall -c  -ffunction-sections  -fdata-sections  -ffreestanding  -fno-builtin -imacros "/home/asset/emulation/qpfuzzer/target-nxp-multiversion/variants/pairing-enabled/project/source/app_preinclude.h" -fmerge-constants -fmacro-prefix-map="$(<D)/"= -mcpu=cortex-m0plus -mthumb -D__REDLIB__ -fstack-usage -specs=redlib.specs -MMD -MP -MF"$(@:%.o=%.d)" -MT"$(@:%.o=%.o)" -MT"$(@:%.o=%.d)" -o "$@" "$<"
	@echo 'Finished building: $<'
	@echo ' '


clean: clean-framework-2f-LowPower-2f-Source-2f-MKW41Z

clean-framework-2f-LowPower-2f-Source-2f-MKW41Z:
	-$(RM) ./framework/LowPower/Source/MKW41Z/PWR.d ./framework/LowPower/Source/MKW41Z/PWR.o ./framework/LowPower/Source/MKW41Z/PWRLib.d ./framework/LowPower/Source/MKW41Z/PWRLib.o ./framework/LowPower/Source/MKW41Z/PWR_BLE.d ./framework/LowPower/Source/MKW41Z/PWR_BLE.o

.PHONY: clean-framework-2f-LowPower-2f-Source-2f-MKW41Z

