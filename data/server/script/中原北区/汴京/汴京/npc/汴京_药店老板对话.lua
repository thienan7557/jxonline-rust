--中原北区 汴京府 药店老板对话

OPTIONS = {}

function main(sel)
	Say("Tiệm ta thuốc nào cũng có, dưỡng thân kiện thể, kéo dài tuổi thọ, bổ máu ích khí, ngươi muốn mua gì?",
		getn(OPTIONS),
		OPTIONS)
end

function yes()
	Sale(99, 1)	-- [09/10/2026] ban giong Quan Nhu Quan Tong Kim (cu: Sale(9)) 			--弹出交易框
end

tinsert(OPTIONS, "Giao dịch/yes")
tinsert(OPTIONS, "Không giao dịch/Cancel")
