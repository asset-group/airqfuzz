################################################################################
# Automatically-generated file. Do not edit!
################################################################################

# Add inputs and outputs from these tool invocations to the build variables 
C_SRCS += \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ant_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ble_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_common_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p3_h_0p5_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p32_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p5_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p7_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_1p0_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p7_h_0p5_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_mode_datarate_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_msk_config.c \
../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_zgbe_config.c 

C_DEPS += \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ant_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ble_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_common_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p3_h_0p5_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p32_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p5_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p7_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_1p0_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p7_h_0p5_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_mode_datarate_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_msk_config.d \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_zgbe_config.d 

OBJS += \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ant_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ble_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_common_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p3_h_0p5_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p32_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p5_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p7_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_1p0_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p7_h_0p5_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_mode_datarate_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_msk_config.o \
./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_zgbe_config.o 


# Each subdirectory must supply rules for building sources it contributes
framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/%.o: ../framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/%.c framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/subdir.mk
	@echo 'Building file: $<'
	@echo 'Invoking: MCU C Compiler'
	arm-none-eabi-gcc -std=gnu99 -D__REDLIB__ -DCPU_MKW41Z512VHT4 -DUSB_KW41 -DFREEDOM -DCPU_MKW41Z512VHT4_cm0plus -DSDK_DEBUGCONSOLE=1 -DCR_INTEGER_PRINTF -D__MCUXPRESSO -D__USE_CMSIS -DDEBUG -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/source" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/SerialManager/Source/I2C_Adapter" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/SerialManager/Source/SPI_Adapter" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/CMSIS" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/OSAbstraction/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/Flash/Internal" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/GPIO" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/Keyboard/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/LED/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/common" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/MemManager/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/Messaging/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/LowPower/Interface/MKW41Z" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/LowPower/Source/MKW41Z" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/Panic/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/RNG/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/NVM/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/NVM/Source" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/SerialManager/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/SerialManager/Source/UART_Adapter" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/TimersManager/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/TimersManager/Source" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/ModuleInfo" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/FunctionLib" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/Lists" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/SecLib" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/host/interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/source/common" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/host/config" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/controller/interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/hci_transport/interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/source/common/gatt_db/macros" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/source/common/gatt_db" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/profiles/battery" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/profiles/device_info" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/bluetooth/profiles/heart_rate" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/MWSCoexistence/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/drivers" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/DCDC/Interface" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/framework/XCVR/MKW41Z4" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/utilities" -I"/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/board" -O0 -fno-common -g -gdwarf-4 -Wall -c  -ffunction-sections  -fdata-sections  -ffreestanding  -fno-builtin -imacros "/home/asset/MCUXpresso_24.12.148/workspace/usbkw41z_kw41z_wireless_examples_bluetooth_heart_rate_sensor_bm/source/app_preinclude.h" -fmerge-constants -fmacro-prefix-map="$(<D)/"= -mcpu=cortex-m0plus -mthumb -D__REDLIB__ -fstack-usage -specs=redlib.specs -MMD -MP -MF"$(@:%.o=%.d)" -MT"$(@:%.o=%.o)" -MT"$(@:%.o=%.d)" -o "$@" "$<"
	@echo 'Finished building: $<'
	@echo ' '


clean: clean-framework-2f-XCVR-2f-MKW41Z4-2f-cfgs_kw4x_3x_2x

clean-framework-2f-XCVR-2f-MKW41Z4-2f-cfgs_kw4x_3x_2x:
	-$(RM) ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ant_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ant_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ble_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_ble_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_common_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_common_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p3_h_0p5_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p3_h_0p5_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p32_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p32_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p5_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p5_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p7_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_0p7_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_1p0_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p5_h_1p0_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p7_h_0p5_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_gfsk_bt_0p7_h_0p5_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_mode_datarate_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_mode_datarate_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_msk_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_msk_config.o ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_zgbe_config.d ./framework/XCVR/MKW41Z4/cfgs_kw4x_3x_2x/fsl_xcvr_zgbe_config.o

.PHONY: clean-framework-2f-XCVR-2f-MKW41Z4-2f-cfgs_kw4x_3x_2x

