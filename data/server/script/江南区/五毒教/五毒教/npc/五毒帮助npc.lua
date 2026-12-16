-- 五毒教帮助NPC
-- By: Dan_Deng(2003-12-06)

function main(sel)
	UTask_wu = GetTask(10)
	player_faction = GetFaction()
	if (player_faction == "少林派") then		-- 本门弟子
		RestoreLife()		-- 本门免费治疗
		RestoreMana()
		RestoreStamina()
		Say("Trong bổn giáo này, mỗi ngày nếu không luyện công thì không thể sống được. Ngươi đến đây tìm ta có chuyện gì?",4,"Tìm hiểu điển cố bổn môn/faction","Tìm hiểu các vị tôn trưởng/member","Tìm hiểu nhiệm vụ /task_get","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 70*256) then				-- 本门出师
		Say("Người đã xuất sư từ bổ giáo ít ai quay trở lại? Ngươi quay lại lần này có chuyện gì vậy?",4,"Ôn lại chuyện năm xưa bổn môn/faction","Nhìn lại đạo hữu năm xưa/member","Ta còn có thể giúp gì không/task_get","Không hỏi nữa!/nothing")
	elseif (player_faction ~= "") then			-- 非本门出师、其它门派（门派不为空即指非新手）
		Say("Ngươi có thể xuyên qua trùng trùng độc vật để vào được đây, xem như là kỳ tài. Bổn giáo tôn trọng những người anh tài. Hoan nghênh tham quan!",3,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Không hỏi nữa!/nothing")
	else													-- 新手
		Say("Ngươi đến để dò thám hay để bái sư? Nếu như không có lễ vật gì ra mắt thì ta không có hứng thú. ",4,"Tìm hiểu quý phái/faction","Tìm hiểu các vị đạo trưởng/member","Tìm hiểu điều kiện nhập môn/task_get","Không hỏi nữa!/nothing")
	end
end

----------------- 门派介绍部份 ----------------------------
function faction()
	Say("Vậy thì ngươi muốn ta giới thiệu về cái gì của bổn môn?",5,"Khởi nguyên môn phái/F1","Vị trí địa lý /F2","Địa vị giang hồ /F3","Đặc sắc môn phái/F4","Không hỏi nữa!/nothing")
end

function F1()
	Say("Bổn giáo chỉ mới thành lập vài năm nay nhưng phát triển rất mạnh. Nội bộ tổ chức nghiêm mật. Giáo chủ Hắc Diện Lang Quân chính là người đã sáng lập nên Ngũ Độc Giáo",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F2()
	Say("Xung quanh bổn giáo là năm ngọn Độc phong Lĩnh, ai muốn vào đây phải qua trùng trùng thử thách. ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F3()
	Say("Tôn chỉ của Ngũ Độc giáo là 'Lợi ích quyết định bạn thù', có lợi mới làm, không quản bất kể chuyện thị phi chính tà. Ngũ Độc giáo còn có 1 điều là 'Kẻ đắc tội với Ngũ Độc giáo, sẽ chết không toàn thây'.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function F4()
	Say("Bổn giáo hành tung ẩn bí,hành động không để lại dấu tích. Ông chủ quán trà bên đường cũng có thể là môn đồ của ngũ độc phái có thể giết người trong nháy mắt, hạ thủ vô tình. Thậm chí những người đồng môn với nhau cũng đều là người vô tình. Giáo đồ với nhau vẫn có thể hạ độc lẫn nhau. Người bị trúng độc sẽ bị xem là bản lĩnh kém cõi",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 成员介绍部份 ----------------------------
function member()
	Say("Muốn tìm hiểu vị nào của bổn giáo?",10,"Giáo chủ Hắc Diện Lang Quân /M01","Kim Xà Hương Chủ Vân Bất Tà /M02","Xích Yết Hương chủ Đồ Dị /M03","Mặc Thù Hương Chủ tang Chu /M04","Ngân Thiềm Hương Chủ Bạch Doanh Doanh /M05","Thanh Ngô Hương Chủ Thang Bật /M06","Độc Nha /M101","Độc Thích /M102","Độc Tâm /M103","Không hỏi nữa!/nothing")
end

function M01()
	Say("Giáo chủ Hắc Diện Lang Quân      Vị trí: Tổng trại      Tọa độ:  220/166<enter>Là người lãnh đạm vô tình, lòng dạ sắt đá, chưa ai thấy hắn cười. Chỉ quan tâm nghiên cứu chế tạo các loại độc dược, muốn dùng độc để thống trị Võ lâm.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M02()
	Say("Kim Xà Hương chủ Vân Bất Tà      Vị trí: Kim Xà trại      Vị trí:156/170<enter> Cử chỉ như nhi nữ, khi hắn nhìn xuống đất cười là đến lúc phải giết người, thiên hạ chỉ có một thú vui là thấy người khác đau đớn vì trúng độc.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M03()
	Say("Xích Yết Hương chủ Đồ Dị      Vị trí: Xích Yết trại      Tọa độ: 169/184<enter> là kẻ tham lam hám lợi. Tuyền Cơ Tử của Côn Lôn pháiđã dùng tiền hối lộ nhờ hắn hạ độc chưởng môn Côn Lôn",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M04()
	Say("Mặc Thù Hương Chủ Tang Chu",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M05()
	Say("Ngân Thiềm Hương chủ Bạch Doanh Doanh      Vị trí: Ngân Thiềm trại  Tọa độ: 220/209<enter> Mặt như hoa đào, tâm như rắn rết, khuôn mặt lúc nào cũng nở một nụ cười lẳng lơ, nhưng ra tay rất độc ác. Cấu kết với Chu Khuyết Côn Lôn phái, muốn mê hoặc  Từ Trung Nguyên của Võ Đang phái.",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M06()
	Say("Thanh Ngô Trại Chủ Thang Bật      Vị trí: Thanh Ngô trại      Tọa độ: 200/201<enter> Độc ác vô sỉ, năm xưa hại chết mẹ của Yên Hiểu Trái (Thúy Yên môn) .",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M101()
	Say("Độc Nha      Vị trí:      Tọa độ: 182/194      Phụ trách: Giao dịch binh khí ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M102()
	Say("Độc Thích      Vị trí:      Tọa độ: 184/193      Phụ trách: Giao dịch trang bị ",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function M103()
	Say("Độc Tâm      Vị trí:      Tọa độ: 187/191      Phụ trách: Giao dịch dược phẩm",2,"Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

----------------- 任务介绍部份 ----------------------------
function task_get()
	UTask_wu = GetTask(10)
	if (UTask_wu < 10*256) then	-- 未入门
		Say("Ngươi hiện chưa nhập môn. Muốn nhập môn, có thể đến bất kỳ Tân Thủ Thôn đệ tử tiếp dẫn của bổn môn.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_enroll","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 10*256) and (UTask_wu < 20*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Nhền nhện và Tín Thạch",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L10","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 20*256) and (UTask_wu < 30*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Nhân Đầu Tráng.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L20","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 30*256) and (UTask_wu < 40*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Mộc Hương Đỉnh.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L30","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 40*256) and (UTask_wu < 50*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Nhãn Kính Vương Mãng Xà.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L40","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 50*256) and (UTask_wu < 60*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Ngọc San Hô.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L50","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 60*256) and (UTask_wu < 70*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Tích Độc Chu.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_L60","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	elseif (UTask_wu >= 70*256) and (UTask_wu < 80*256) then
		Say("Ngươi hiện đang tiếp nhận là nhiệm vụ Trùng phản sư môn.",4,"Tiếp tục tìm hiểu nhiệm vụ hiện tại/T_return","Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	else
		Say("Ngươi có thể tự do ra vào môn phái, tạm thời không có nhiệm vụ mới.",3,"Tìm hiểu những nhiệm vụ khác/T_all","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
	end
end

function T_all()
	Say("Muốn tìm hiểu nhiệm vụ gì?",10,"Nhiệm vụ nhập môn/T_enroll","Nhiệm vụ Nhền Nhện và Tín Thạch /T_L10","Nhiệm vụ Nhân Đầu Tráng /T_L20","Nhiệm vụ Mộc Hương Đỉnh /T_L30","nhiệm vụ Nhãn Kính Vương Mãng Xà  /T_L40","Nhiệm vụ Ngọc San Hô /T_L50","Nhiệm vụ Từ Độc Chu  /T_L60","Nhiệm vụ trùng phản sư môn/T_return","Tìm hiểu những vấn đề khác/main","Không hỏi nữa!/nothing")
end

function T_enroll()
	Talk(1,"t_all","Muốn nhập môn học nghệ, chỉ cần thuộc hệ Mộc và đạt đến cấp 10. Đến bất kỳ Tân thủ thôn nào để gặp đệ tử tiếp dẫn của bổn môn là được. Sau đó lần lượt hoàn thành 5 Nhiệm vụ của môn phái. Sẽ học được võ công,được phong Danh hiệu. Sau khi hoàn thành Nhiệm vụ xuất sư sẽ thành nghệ xuất sư ")
end

function T_L10()
	Talk(5,"t_all","Sau khi nhập môn và đẳng cấp đã đạt đến 10, ngươi có thể tiếp nhận nhiệm vụ Nhền nhện và Tín thạch. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Đoạt Hồn Tản Nhân, học được võ công Ngũ Độc Đao pháp,Ngũ Độc Chưởng Pháp","Bước 1: Đến Mặc Thù trại gặp Tang Chu, tiếp nhận nhiệm vụ, đi bắt 10 con Nhện và mua 10 bao Tín Thạch cho bà ta luyện công","Bước 2: Đến Nhạn Đãng sơn bắt 10 con nhện","Bước 3: Đến Dược điếm ở Long Tuyền thôn mua 10 bao Tín Thạch","Bước 4: Trở về Mặc Thù trại, giao Nhền nhện và Tín thạch cho Tang Chu. Hoàn thành nhiệm vụ.")
end

function T_L20()
	Talk(4,"t_all","Hoàn thành nhiệm vụ Nhền nhện và Tín thạch và đẳng cấp đạt đến 20,ngươi có thể tiếp nhận nhiệm vụ Nhân đầu tráng. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Thôi Mệnh Sứ Giả, học được võ công Xích Diệm thực Thiên, Tạp Nan Dược Kinh","Bước 1: Đến Ngân Thiềm trại gặp Bạch Doanh Doanh, tiếp nhận nhiệm vụ, đi giết La Tiêu Thất Quỷ, lấy về 7 cái đầu!","Bước 2: Đến La Tiêu sơn, đánh bại La Tiêu Thất Quỷ ","Bước 3: Trở về Ngân Thiềm trại, gặp Bạch Doanh Doanh phục mệnh, hoàn thành nhiệm vụ.")
end

function T_L30()
	Talk(6,"t_all","Hoàn thành nhiệm vụ Nhân đầu tráng và đẳng cấp đạt đến 30,ngươi có thể tiếp nhận nhiệm vụ Mộc Hương Đỉnh. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Hắc Am Diêm La, học được võ công U Minh Khô Lâu, Vô Hình Độc, Bách Độc Xuyên Tâm, Băng Lam Huyền Tinh","Bước 1: Đến Xích Yết trại gặp Đồ Dị, tiếp nhận nhiệm vụ, đi trừ phản đồ lấy lại Mộc Hương Đỉnh.","Bước 2: Đến Vũ Di sơn, đánh bại Phản đồ, lấy được Mộc Hương Đỉnh.","Bước 3: Trở về Xích Yết trại, Đồ Dị phát hịên Mộc Hương Đỉnh là giả, cần phải đi lấy lại Mộc Hương Đỉnh thật","Bước 4: Trở lại Vũ Di sơn, đánh bại phản đồ Đầu Mục, lấy được Mộc Hương Đỉnh thật!","Bước 5: Trở lại Xích Yết trại, giao Mộc Hương Đỉnh thật cho Đồ Dị, hoàn thành nhiệm vụ.")
end

function T_L40()
	Talk(5,"t_all","Hoàn thành nhiệm vụ Mộc Hương Đỉnh và đẳng cấp đạt đến 40, ngươi có thể tiếp nhận nhiệm vụ Nhãn Kính Vương Mãng Xà. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Vô Đổng La Sát, học được võ công Vạn Độc Thực Tâm, Xuyên Y Phá Giáp","Bước 1: Đến Kim Xà trại gặpVân Bất Tà, tiếp nhận nhiệm vụ, đến Kim Xà Huyết Trạch bắt cho Vân Bất Tà 1 con Nhãn Kính Vương Mãng Xà.","Bước 2: Trước khi đi vào Kim Xà Huyết Trạch cần đến Dược điếm mua Xạ Hương","Bước 3: vào Kim Xà Huyết Trạch, đánh bại Nhãn Kính Vương Mãng Xà ","Bước 4: Trở về Kim Xà trại, giao Nhãn Kính Vương Mãng Xà cho Vân Bất Tà, hoàn thành nhiệm vụ.")
end

function T_L50()
	Talk(6,"t_all","Hoàn thành nhiệm vụ Nhãn Kính Vương Mãng Xà và đẳng cấp đạt đến 50, ngươi có thể tiếp nhận nhiệm vụ Ngọc san hô. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là Co Độc Tôn Giả, học được võ công Xuyên Tâm Độc Thích","Bước 1: Đến Thanh Ngô trại gặp Thang Bật, tiếp nhận nhiệm vụ, đi đoạt lại Ngọc san hô.","Bước 2: Đến Vũ Di sơn, vào Ngọc Hoa động, đánh bại Lưu Khấu, biết được Ngọc san hô đã bị mang vào Nghiệt Long động","Bước 3: Tiếp tục vào Nghiệt Long động, đánh bại cường đạo, lấy được Ngọc san hô.","Bước 4: Trở về Thanh Ngô trại, giao Ngọc san hô cho Thang Bật, hoàn thành nhiệm vụ.")
end

function T_L60()
	Talk(5,"t_all","Hoàn thành nhiệm vụ Ngọc san hô vàđẳng cấp đạt đến 50, ngươi có thể tiếp nhận nhiệm vụ Tích Độc Chu. Thông qua hoàn thành nhiệm vụ này, ngươi được phong là U Minh Quỷ Sứ, thuận lợi xuất sư.","Bước 1: Đến Tổng trại gặp giáo chủ Hắc Diện Lang Quân, tiếp nhận nhiệm vụ, đoạt lại Tích Độc Chu từ tay Nhạn Đãng phái","Bước 2: Đến Nhạn Đãng sơn, vào Dương Giác động đánh bại vô số đệ tử Nhạn Đãng phái, cuối cùng chưởng môn của chúng phải lộ diện","Bước 3: Đánh bại Chưởng môn Nhạn Đãng pháí, lấy lại Tích Độc Chu.","Bước 4: Trở về Tổng trại, giao Tích Độc Chu cho Hắc Diện Lang Quân, hoàn thành nhiệm vụ.")
end

function T_return()
	Talk(3,"t_all","Thông qua trùng phản sư môn, ngươi được phong là U Minh Quỷ Vương, học được tuyệt học trấn phái Ngũ Độc Kỳ Kinh, võ công Thiên Cương Địa Sát, Chu Cáp Thanh Minh","Bước 1: Sau khi đẳng cấp đạt đến cấp 60, đến Tổng trại gặp giáo chủ Hắc Diện Lang Quân, xin trùng phản Ngũ Độc giáo","Bước 2: Tặng cho môn phái 50000 lượng, trùng phản Ngũ Độc giáo")
end

----------------- 结束 ---------------------------
function nothing()
end
