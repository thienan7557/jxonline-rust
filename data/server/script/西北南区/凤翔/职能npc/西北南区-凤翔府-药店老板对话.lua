--西北南区 凤翔府 药店老板对话

OPTIONS = {}

function main(sel)
	Say("Thuốc của bổn tiệm toàn là thứ thượng hạng, có bệnh trị bệnh, không bệnh cường thân, có muốn mua một ít không? ",
		getn(OPTIONS),
		OPTIONS)
end

function yes()
	Sale(99, 1)	-- [09/10/2026] ban giong Quan Nhu Quan Tong Kim (cu: Sale(12)) 		--弹出交易框
end;

tinsert(OPTIONS, "Giao dịch/yes")
tinsert(OPTIONS, "Không giao dịch/Cancel")
