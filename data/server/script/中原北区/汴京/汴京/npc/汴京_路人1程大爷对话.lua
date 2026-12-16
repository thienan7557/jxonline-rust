--中原北区 汴京府 路人1程大爷对话
-----------------------------------------------------------------------
function main(sel)

if(GetItemCount(351) >= 1)then
	Say("Người Kim tặng cho chúng ta một số bảo bối, giao cho chúng ta nhiệm vụ đi tìm tấm địa đồ 'Sơn hà xã tắc' gì đó. Không biết là nó có công dụng gì?",4,"Ta tìm được 1 miếng Toái phiến /gift1","Ta tìm được 2 miếng Toái phiến /gift2","Ta tìm được 1 miếng Toái phiến /gift3","Ta không đổi đâu /no")
else
	default()
end

end;

-----------------------------------------------------------------------

function default()
	i = random(0,2)
	if (i == 0) then
		Talk(1,"","Biện Kinh này nổi tiếng là nhờ có tòa Thiết Tháp, nhưng trong đó lại có nhiều bí ẩn...")
	elseif (i == 1) then
		Talk(1,"","Bây giờ Biện Kinh này đã bị người Kim chiếm rồi! Chúng ta sẽ phải sống những tháng ngày cực khổ!")
	else
		Talk(1,""," Hoàng thượng chỉ biết hưởng phúc một mình ở phương Nam, làm gì biết quan tâm đến sự thống khổ của bá tánh! ")
	end
end

-----------------------------------------------------------------------

function gift1()
if(GetItemCount(351) >= 3)then
	DelItem(351)
	DelItem(351)
	DelItem(351)
	for i = 1, 3 do
		x = 238 + random(0,2)
		AddEventItem(x)			-- 随机给宝石
		AddEventItem(353)			-- 猩红宝石
--		AddItem(6, 1, 21, 1, 0, 0, 0)			-- 猩红宝石
	end
	Say("Tấm bản đồ của ngươi ta đã lấy rồi, tặng cho ngươi những thứ này, ngươi hãy giữ lấy. Mấy năm nay không được yên ổn lắm! ",0)
else
	Say("Người bạn trẻ không nên khinh thường người già! Ngươi làm gì có 3 mảnh bản đồ?",0)
end
end

-----------------------------------------------------------------------

function gift2()
if(GetItemCount(351) >= 2)then
	DelItem(351)
	DelItem(351)
	x = 238 + random(0,2)
	AddEventItem(x)
	AddEventItem(353)			-- 猩红宝石
--	AddItem(6, 1, 21, 1, 0, 0, 0)			-- 猩红宝石
	Say("Tấm bản đồ của ngươi ta đã lấy rồi, tặng cho ngươi những thứ này, ngươi hãy giữ lấy. Mấy năm nay không được yên ổn lắm! ",0)
else
	Say("Người bạn trẻ không nên khinh thường người già! Ngươi làm gì có 3 mảnh bản đồ?",0)
end
end

-----------------------------------------------------------------------

function gift3()
if(GetItemCount(351) >= 1)then
	DelItem(351)
	AddEventItem(353)			-- 猩红宝石
--	AddItem(6, 1, 21, 1, 0, 0, 0)			-- 猩红宝石
	Say("Tấm bản đồ của ngươi ta đã lấy rồi, tặng cho ngươi những thứ này, ngươi hãy giữ lấy. Mấy năm nay không được yên ổn lắm! ",0)
else
	Talk(1,"","Người bạn trẻ không nên khinh thường người già! Ngươi làm gì có 3 mảnh bản đồ?")
end
end

-----------------------------------------------------------------------

function no()
end

-----------------------------------------------------------------------
