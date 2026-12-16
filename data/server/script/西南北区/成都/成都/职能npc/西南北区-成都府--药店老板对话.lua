--西南北区 成都府 药店老板对话
Include("\\script\\config\\cfg_features.lua")
-- 炼制混元灵露
function refine()
	DynamicExecute("\\script\\global\\jingli.lua", "dlg_entrance", PlayerIndex)
end

function main(sel)
	local tbSay = {}
	tinsert(tbSay,"Giao dịch/yes")
	if CFG_HONNGUYENLINHLO == 1 then
		tinsert(tbSay,"Ta muốn chế tạo Hỗn Nguyên Linh Lộ/refine")
	end
	tinsert(tbSay,"Không giao dịch/Cancel")
	Say("Lúc ta còn trẻ, muốn làm một danh y giống như Hoa Đà, sau này lập gia thất sinh con đẻ cái, vì nuôi mấy miệng ăn mà chỉ có thể mở cái tiệm thuốc này thôi. Chao!Con người của ta, nhiều chuyện nãy giờ mà vẫn chưa hỏi khách quan cần mua thuốc gì?",getn(tbSay),tbSay)
end

function yes()
	Sale(99, 1)	-- [09/10/2026] ban giong Quan Nhu Quan Tong Kim (cu: Sale(15)) 		--弹出交易框
end
